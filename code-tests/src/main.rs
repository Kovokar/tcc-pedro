use std::io::{self, Write};
use std::time::Instant;

use crypto1_lab::{decrypt, encrypt, find_text_key_with_progress};

fn main() {
    if let Err(error) = run() {
        eprintln!("Erro: {error}");
        eprintln!("Uso:");
        eprintln!("  cargo run -- cifrar <chave_hex> <texto>");
        eprintln!("  cargo run -- decifrar <chave_hex> <texto_cifrado_hex>");
        eprintln!("  cargo run -- buscar <texto_cifrado_hex> <trecho_conhecido> <chave_inicial_hex> <chave_final_hex>");
        std::process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [action, key_hex, value] if matches!(action.as_str(), "cifrar" | "encrypt") => {
            let key = parse_key(key_hex)?;
            let ciphertext = encrypt(key, value.as_bytes()).map_err(|error| error.to_string())?;
            println!("{}", encode_hex(&ciphertext));
        }
        [action, key_hex, value] if matches!(action.as_str(), "decifrar" | "decrypt") => {
            let key = parse_key(key_hex)?;
            let ciphertext = decode_hex(value)?;
            let plaintext = decrypt(key, &ciphertext).map_err(|error| error.to_string())?;
            let text = String::from_utf8(plaintext).map_err(|_| {
                "o resultado não é um texto UTF-8 válido; confira a chave e o hexadecimal"
                    .to_string()
            })?;
            println!("{text}");
        }
        [action, ciphertext_hex, fragment, start_hex, end_hex]
            if matches!(action.as_str(), "buscar" | "search") =>
        {
            let ciphertext = decode_hex(ciphertext_hex)?;
            let start = parse_key(start_hex)?;
            let end = parse_key(end_hex)?;
            if start > end {
                return Err("informe uma faixa crescente de chaves de 48 bits".into());
            }
            if fragment.len() < 3 {
                return Err("o trecho conhecido precisa ter pelo menos 3 bytes".into());
            }
            if fragment.len() > ciphertext.len() {
                return Err("o trecho não pode ser maior que a mensagem cifrada".into());
            }
            let total = end - start + 1;
            println!("Quantidade máxima de chaves nesta busca: {total}");
            print!("Digite y para iniciar: ");
            io::stdout().flush().map_err(|error| error.to_string())?;
            let mut answer = String::new();
            io::stdin()
                .read_line(&mut answer)
                .map_err(|error| error.to_string())?;
            if !answer.trim().eq_ignore_ascii_case("y") {
                println!("Busca cancelada.");
                return Ok(());
            }
            let started = Instant::now();
            let result =
                find_text_key_with_progress(&ciphertext, fragment, start, end, |tested, total| {
                    println!(
                        "Progresso: {tested}/{total} chaves ({:.9}%)",
                        tested as f64 * 100.0 / total as f64
                    );
                })
                .map_err(|error| error.to_string())?;
            let elapsed = started.elapsed();
            match result {
                Some(found) => {
                    println!("Possível chave: {:012x}", found.key);
                    println!("Texto: {}", found.plaintext);
                    println!("Chaves testadas: {}", found.tested);
                    println!("Tempo até encontrar: {:.3} s", elapsed.as_secs_f64());
                }
                None => {
                    println!("Nenhuma chave compatível na faixa informada.");
                    println!("Tempo total da busca: {:.3} s", elapsed.as_secs_f64());
                }
            }
        }
        _ => {
            return Err(
                "comando ou quantidade de argumentos inválidos; use aspas em textos com espaços"
                    .into(),
            )
        }
    }
    Ok(())
}

fn parse_key(value: &str) -> Result<u64, String> {
    if value.len() != 12 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("a chave deve conter exatamente 12 dígitos hexadecimais".into());
    }
    u64::from_str_radix(value, 16).map_err(|_| "chave hexadecimal inválida".into())
}

fn encode_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0xf) as usize] as char);
    }
    output
}

fn decode_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("o texto cifrado deve ser hexadecimal com número par de dígitos".into());
    }
    value
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let pair = std::str::from_utf8(pair).expect("dígitos ASCII verificados");
            u8::from_str_radix(pair, 16).map_err(|_| "hexadecimal inválido".into())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{decode_hex, encode_hex, parse_key};

    #[test]
    fn key_and_hex_inputs_are_validated() {
        assert_eq!(parse_key("000102030405").unwrap(), 0x0001_0203_0405);
        assert!(parse_key("000102").is_err());
        assert!(decode_hex("abc").is_err());
        assert!(decode_hex("zz").is_err());
        assert_eq!(
            decode_hex(&encode_hex(&[0, 1, 254, 255])).unwrap(),
            [0, 1, 254, 255]
        );
    }
}
