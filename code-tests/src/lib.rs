//! Implementação educacional do núcleo da cifra de fluxo Crypto1.
//!
//! A ordem dos bits da chave e das palavras segue a convenção de `crapto1`.
//! A autenticação completa do MIFARE Classic não está implementada: durante
//! uma sessão real, UID e desafios também participam da inicialização.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

const MAX_KEY: u64 = 0x0000_ffff_ffff_ffff;
const PROGRESS_INTERVAL: u64 = 1_000_000;
const SEARCH_CHUNK_SIZE: u64 = 4_096;
const MASK_24: u32 = 0x00ff_ffff;
const TAPS_ODD: u32 = 0x29ce5c;
const TAPS_EVEN: u32 = 0x870804;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Crypto1Error {
    InvalidKey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySearchError {
    InvalidRange,
    FragmentTooShort,
    FragmentLongerThanMessage,
}

impl std::fmt::Display for KeySearchError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRange => write!(
                formatter,
                "informe uma faixa crescente de chaves de 48 bits"
            ),
            Self::FragmentTooShort => write!(
                formatter,
                "o trecho conhecido precisa ter pelo menos 3 bytes"
            ),
            Self::FragmentLongerThanMessage => {
                write!(
                    formatter,
                    "o trecho não pode ser maior que a mensagem cifrada"
                )
            }
        }
    }
}

impl std::error::Error for KeySearchError {}

/// Candidato encontrado por uma busca em uma faixa de chaves.
///
/// O trecho conhecido e o UTF-8 válido não garantem que a chave seja única.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySearchMatch {
    pub key: u64,
    pub plaintext: String,
    pub tested: u64,
}

impl std::fmt::Display for Crypto1Error {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidKey => write!(formatter, "a chave precisa ter no máximo 48 bits"),
        }
    }
}

impl std::error::Error for Crypto1Error {}

/// Estado interno da cifra, dividido em duas metades de 24 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Crypto1 {
    odd: u32,
    even: u32,
}

impl Crypto1 {
    /// Carrega uma chave de 48 bits em um estado inicial.
    pub fn new(key: u64) -> Result<Self, Crypto1Error> {
        if key > MAX_KEY {
            return Err(Crypto1Error::InvalidKey);
        }

        let mut state = Self { odd: 0, even: 0 };
        for index in (1..48).step_by(2).rev() {
            state.odd = (state.odd << 1) | key_bit(key, (index - 1) ^ 7);
            state.even = (state.even << 1) | key_bit(key, index ^ 7);
        }
        Ok(state)
    }

    /// Emite um bit do fluxo de chave e avança o estado em um ciclo.
    ///
    /// Para obter apenas o fluxo de chave, passe entrada zero e `false`.
    /// `encrypted_input = true` inclui o bit emitido na realimentação,
    /// conforme a convenção de entrada cifrada usada na autenticação.
    pub fn clock_bit(&mut self, input: u8, encrypted_input: bool) -> u8 {
        let output = filter(self.odd);
        let feedback = (u32::from(input & 1)
            ^ u32::from(output & u8::from(encrypted_input))
            ^ (self.odd & TAPS_ODD).count_ones()
            ^ (self.even & TAPS_EVEN).count_ones())
            & 1;

        let shifted_even = ((self.even << 1) | feedback) & MASK_24;
        self.even = self.odd;
        self.odd = shifted_even;
        output
    }

    /// Emite oito bits; o primeiro é o bit menos significativo do byte.
    pub fn clock_byte(&mut self, input: u8, encrypted_input: bool) -> u8 {
        let mut output = 0_u8;
        for bit in 0..8 {
            output |= self.clock_bit((input >> bit) & 1, encrypted_input) << bit;
        }
        output
    }

    /// Emite 32 bits na ordem de bits do protocolo MIFARE Classic.
    pub fn clock_word(&mut self, input: u32, encrypted_input: bool) -> u32 {
        let mut output = 0_u32;
        for bit in 0..32 {
            let position = bit ^ 24;
            let input_bit = ((input >> position) & 1) as u8;
            output |= u32::from(self.clock_bit(input_bit, encrypted_input)) << position;
        }
        output
    }

    /// Aplica o fluxo de chave por XOR. A operação também serve para decifrar.
    pub fn xor_in_place(&mut self, data: &mut [u8]) {
        for byte in data {
            *byte ^= self.clock_byte(0, false);
        }
    }
}

/// Cifra bytes partindo de um novo estado carregado com `key`.
pub fn encrypt(key: u64, plaintext: &[u8]) -> Result<Vec<u8>, Crypto1Error> {
    transform(key, plaintext)
}

/// Decifra bytes partindo do mesmo estado inicial usado na cifragem.
pub fn decrypt(key: u64, ciphertext: &[u8]) -> Result<Vec<u8>, Crypto1Error> {
    transform(key, ciphertext)
}

/// Testa uma faixa inclusiva de chaves contra uma mensagem de texto cifrada.
///
/// O trecho conhecido serve apenas para identificar *candidatos*. Um trecho
/// curto pode produzir falsos positivos. A busca começa do estado simples
/// usado pelas funções `encrypt` e `decrypt`, e não de uma sessão MIFARE real.
pub fn find_text_key(
    ciphertext: &[u8],
    known_fragment: &str,
    start_key: u64,
    end_key: u64,
) -> Result<Option<KeySearchMatch>, KeySearchError> {
    find_text_key_with_progress(ciphertext, known_fragment, start_key, end_key, |_, _| {})
}

/// Como `find_text_key`, mas informa o progresso a cada milhão de chaves testadas.
/// O callback recebe a quantidade testada e o total da faixa inclusiva.
pub fn find_text_key_with_progress<F: FnMut(u64, u64)>(
    ciphertext: &[u8],
    known_fragment: &str,
    start_key: u64,
    end_key: u64,
    on_progress: F,
) -> Result<Option<KeySearchMatch>, KeySearchError> {
    let worker_count = thread::available_parallelism().map_or(1, |count| count.get());
    find_text_key_with_progress_interval(
        ciphertext,
        known_fragment,
        start_key,
        end_key,
        PROGRESS_INTERVAL,
        worker_count,
        on_progress,
    )
}

fn find_text_key_with_progress_interval<F: FnMut(u64, u64)>(
    ciphertext: &[u8],
    known_fragment: &str,
    start_key: u64,
    end_key: u64,
    progress_interval: u64,
    worker_count: usize,
    mut on_progress: F,
) -> Result<Option<KeySearchMatch>, KeySearchError> {
    if start_key > end_key || end_key > MAX_KEY {
        return Err(KeySearchError::InvalidRange);
    }
    let total = end_key - start_key + 1;
    let fragment = known_fragment.as_bytes();
    if fragment.len() < 3 {
        return Err(KeySearchError::FragmentTooShort);
    }
    if fragment.len() > ciphertext.len() {
        return Err(KeySearchError::FragmentLongerThanMessage);
    }

    let next_offset = AtomicU64::new(0);
    let tested = AtomicU64::new(0);
    let best_key = AtomicU64::new(MAX_KEY + 1);
    let best_match = Mutex::new(None::<(u64, String)>);
    let mut next_progress = progress_interval;
    let worker_count = worker_count
        .max(1)
        .min(total.div_ceil(SEARCH_CHUNK_SIZE) as usize);
    let observer = thread::current();

    thread::scope(|scope| {
        let mut workers = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            workers.push(scope.spawn(|| {
                let mut plaintext = ciphertext.to_vec();
                loop {
                    let offset = next_offset.fetch_add(SEARCH_CHUNK_SIZE, Ordering::Relaxed);
                    if offset >= total || start_key + offset >= best_key.load(Ordering::Relaxed) {
                        break;
                    }
                    let chunk_end = (offset + SEARCH_CHUNK_SIZE).min(total);
                    let mut local_tested = 0_u64;
                    for index in offset..chunk_end {
                        let key = start_key + index;
                        if key >= best_key.load(Ordering::Relaxed) {
                            break;
                        }
                        let mut cipher = Crypto1::new(key).expect("faixa de 48 bits validada");
                        local_tested += 1;
                        let mut possible_utf8 = true;
                        for (position, &encrypted) in ciphertext.iter().enumerate() {
                            plaintext[position] = encrypted ^ cipher.clock_byte(0, false);
                            if let Err(error) = std::str::from_utf8(&plaintext[..=position]) {
                                if error.error_len().is_some() {
                                    possible_utf8 = false;
                                    break;
                                }
                            }
                        }
                        if possible_utf8
                            && plaintext
                                .windows(fragment.len())
                                .any(|part| part == fragment)
                        {
                            if let Ok(text) = std::str::from_utf8(&plaintext) {
                                let mut found = best_match.lock().expect("resultado disponível");
                                if found.as_ref().is_none_or(|(best, _)| key < *best) {
                                    *found = Some((key, text.to_owned()));
                                    best_key.store(key, Ordering::Relaxed);
                                }
                                break;
                            }
                        }
                    }
                    tested.fetch_add(local_tested, Ordering::Relaxed);
                }
                observer.unpark();
            }));
        }

        loop {
            let current = tested.load(Ordering::Relaxed);
            while next_progress <= current {
                on_progress(next_progress, total);
                next_progress += progress_interval;
            }
            if workers.iter().all(thread::ScopedJoinHandle::is_finished) {
                break;
            }
            thread::park_timeout(Duration::from_millis(50));
        }
        let current = tested.load(Ordering::Relaxed);
        while next_progress <= current {
            on_progress(next_progress, total);
            next_progress += progress_interval;
        }
    });

    let tested = tested.load(Ordering::Relaxed);
    let found = best_match.into_inner().expect("resultado disponível");
    Ok(found.map(|(key, plaintext)| KeySearchMatch {
        key,
        plaintext,
        tested,
    }))
}

fn transform(key: u64, input: &[u8]) -> Result<Vec<u8>, Crypto1Error> {
    let mut cipher = Crypto1::new(key)?;
    let mut output = input.to_vec();
    cipher.xor_in_place(&mut output);
    Ok(output)
}

fn key_bit(key: u64, position: usize) -> u32 {
    ((key >> position) & 1) as u32
}

// Tabelas booleanas da função de saída, derivadas da documentação pública
// de engenharia reversa do Crypto1.
fn filter(state: u32) -> u8 {
    let groups = [
        (0xf22c0_u32, 0),
        (0x6c9c0, 4),
        (0x3c8b0, 8),
        (0x1e458, 12),
        (0x0d938, 16),
    ];
    let mut index = 0_u32;
    for (position, (table, shift)) in groups.into_iter().enumerate() {
        let nibble = (state >> shift) & 0xf;
        index |= (table >> nibble) & (1 << (4 - position));
    }
    ((0xec57_e80a_u32 >> index) & 1) as u8
}

#[cfg(test)]
mod tests {
    use super::{
        decrypt, encrypt, find_text_key, find_text_key_with_progress_interval, Crypto1,
        Crypto1Error, KeySearchError,
    };

    #[test]
    fn reference_word_from_known_key() {
        let mut cipher = Crypto1::new(0x0001_0203_0405).unwrap();
        assert_eq!(cipher.clock_word(0, false), 0x70c1_9238);
    }

    #[test]
    fn encrypt_then_decrypt_utf8_bytes() {
        let key = 0x0001_0203_0405;
        let plaintext = "Olá, TCC!".as_bytes();
        let ciphertext = encrypt(key, plaintext).unwrap();
        assert_eq!(
            ciphertext,
            [0x3f, 0xad, 0x51, 0x99, 0x75, 0x56, 0xa9, 0xd0, 0x3f, 0x8a]
        );
        assert_eq!(decrypt(key, &ciphertext).unwrap(), plaintext);
    }

    #[test]
    fn invalid_key_is_rejected() {
        assert_eq!(encrypt(1 << 48, b"teste"), Err(Crypto1Error::InvalidKey));
    }

    #[test]
    fn different_key_does_not_recover_plaintext() {
        let ciphertext = encrypt(0x0001_0203_0405, b"teste").unwrap();
        assert_ne!(decrypt(0x0001_0203_0406, &ciphertext).unwrap(), b"teste");
    }

    #[test]
    fn finds_key_in_inclusive_range_and_recovers_message() {
        let ciphertext = encrypt(0x2a, b"TCC: ensaio autorizado").unwrap();
        let found = find_text_key(&ciphertext, "TCC:", 0, 0x2a)
            .unwrap()
            .unwrap();
        assert_eq!(found.key, 0x2a);
        assert_eq!(found.plaintext, "TCC: ensaio autorizado");
        assert_eq!(found.tested, 43);
    }

    #[test]
    fn finds_three_byte_fragment_inside_message() {
        let ciphertext = [0x3f, 0xad, 0x51, 0x99, 0x75, 0x56, 0xa9, 0xd0, 0x3f];
        let found = find_text_key(&ciphertext, "TCC", 0x0001_0203_0000, 0x0001_0203_0fff)
            .unwrap()
            .unwrap();
        assert_eq!(found.key, 0x0001_0203_0405);
        assert_eq!(found.plaintext, "Olá, TCC");
    }

    #[test]
    fn search_accepts_multibyte_utf8_text() {
        let ciphertext = encrypt(0x2a, "Olá, 🦀 TCC".as_bytes()).unwrap();
        let found = find_text_key(&ciphertext, "🦀 TCC", 0, 0x2a)
            .unwrap()
            .unwrap();
        assert_eq!(found.key, 0x2a);
        assert_eq!(found.plaintext, "Olá, 🦀 TCC");
    }

    #[test]
    fn parallel_search_finds_key_in_later_chunk() {
        let ciphertext = encrypt(5_000, b"Texto de teste unico para busca paralela").unwrap();
        let found = find_text_key_with_progress_interval(
            &ciphertext,
            "teste unico",
            0,
            9_000,
            1_000_000,
            4,
            |_, _| {},
        )
        .unwrap()
        .unwrap();
        assert_eq!(found.key, 5_000);
        assert_eq!(found.plaintext, "Texto de teste unico para busca paralela");
    }

    #[test]
    fn reports_absent_key_and_invalid_search_inputs() {
        let ciphertext = encrypt(0x2a, b"TCC: exemplo").unwrap();
        assert_eq!(find_text_key(&ciphertext, "TCC:", 0, 0x29).unwrap(), None);
        assert_eq!(
            find_text_key(&ciphertext, "TCC:", 10, 9),
            Err(KeySearchError::InvalidRange)
        );
        assert_eq!(
            find_text_key(&ciphertext, "T", 0, 10),
            Err(KeySearchError::FragmentTooShort)
        );
    }

    #[test]
    fn progress_reports_each_interval() {
        let ciphertext = encrypt(0x2a, b"TCC: ensaio autorizado").unwrap();
        let mut updates = Vec::new();
        let found = find_text_key_with_progress_interval(
            &ciphertext,
            "trecho inexistente",
            0,
            6,
            3,
            1,
            |tested, total| updates.push((tested, total)),
        )
        .unwrap();
        assert_eq!(found, None);
        assert_eq!(updates, [(3, 7), (6, 7)]);
    }
}
