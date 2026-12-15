use ara643::{grafico, nucleo, sha256};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

#[test]
fn sha256_vetores_oficiais() {
    assert_eq!(
        sha256::sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256::sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    // vetor longo do FIPS 180-4 (56 bytes, força um segundo bloco)
    assert_eq!(
        sha256::sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256::sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn hmac_vetores_rfc4231() {
    // caso 1
    assert_eq!(
        sha256::hmac_hex(&[0x0b; 20], b"Hi There"),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
    // caso 2
    assert_eq!(
        sha256::hmac_hex(b"Jefe", b"what do ya want for nothing?"),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    // caso 6: chave maior que o bloco (131 bytes) é resumida antes
    assert_eq!(
        sha256::hmac_hex(
            &[0xaa; 131],
            b"Test Using Larger Than Block-Size Key - Hash Key First"
        ),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
}

#[test]
fn assinar_e_verificar() {
    let livro = nucleo::livro_demo();
    assert_eq!(livro.len(), 3);
    assert!(nucleo::verificar_cadeia(&livro).is_ok());
    assert!(nucleo::verificar_registro(
        &livro[0],
        nucleo::DOC_CONTRATO.as_bytes(),
        nucleo::CHAVE_DEMO.as_bytes()
    )
    .is_ok());
}

#[test]
fn documento_adulterado_falha() {
    let livro = nucleo::livro_demo();
    let adulterado = nucleo::DOC_CONTRATO.replace("4.800", "9.800");
    let erro = nucleo::verificar_registro(
        &livro[0],
        adulterado.as_bytes(),
        nucleo::CHAVE_DEMO.as_bytes(),
    )
    .unwrap_err();
    assert!(erro.contains("alterado"), "{erro}");
}

#[test]
fn chave_errada_falha() {
    let livro = nucleo::livro_demo();
    let erro = nucleo::verificar_registro(
        &livro[0],
        nucleo::DOC_CONTRATO.as_bytes(),
        b"outra-chave",
    )
    .unwrap_err();
    assert!(erro.contains("não confere"), "{erro}");
}

#[test]
fn cadeia_quebra_com_adulteracao_e_remocao() {
    let mut livro = nucleo::livro_demo();
    livro[1].signatario = "Impostor".to_string();
    assert_eq!(nucleo::verificar_cadeia(&livro), Err(2));

    let mut livro = nucleo::livro_demo();
    livro.remove(1);
    assert!(nucleo::verificar_cadeia(&livro).is_err());
}

#[test]
fn nao_assina_por_cima_de_livro_quebrado() {
    let mut livro = nucleo::livro_demo();
    livro[0].hash = "f".repeat(64);
    assert!(nucleo::assinar_no_livro(
        &livro, "novo.txt", b"conteudo", "Ana", "2026-12-15", b"chave"
    )
    .is_err());
}

#[test]
fn registro_json_roundtrip() {
    let livro = nucleo::livro_demo();
    let texto: Vec<String> = livro.iter().map(nucleo::registro_json).collect();
    let relido = nucleo::parse_livro(&texto.join("\n")).unwrap();
    assert_eq!(relido, livro);
}

#[test]
fn entradas_invalidas() {
    assert!(nucleo::assinar("", b"x", "Ana", "2026-12-15", b"k", 1, nucleo::GENESE).is_err());
    assert!(nucleo::assinar("d.txt", b"x", "", "2026-12-15", b"k", 1, nucleo::GENESE).is_err());
    assert!(nucleo::assinar("d.txt", b"x", "Ana", "", b"k", 1, nucleo::GENESE).is_err());
    assert!(nucleo::assinar("d.txt", b"x", "Ana", "2026-12-15", b"", 1, nucleo::GENESE).is_err());
    assert!(nucleo::parse_livro("isto não é json").is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    let demo = nucleo::demo();
    assert_eq!(demo, nucleo::demo());
    assert!(demo.contains("\"assinaturas\": 3"));
    assert!(demo.contains("\"verificadas\": 3"));
    assert!(demo.contains("\"cadeia_valida\": true"));
    assert!(demo.contains("\"adulteracao_detectada\": true"));
    assert!(demo.contains("NÃO é ICP-Brasil"));
    assert!(!demo.contains(nucleo::CHAVE_DEMO), "a chave nunca aparece");
    let svg = grafico::grafico_svg();
    assert_eq!(svg, grafico::grafico_svg());
    assert!(svg.contains("não é ICP-Brasil"));
}

#[test]
fn api_assinar_e_verificar_json() {
    let corpo = "{\"documento\":\"contrato.txt\",\"conteudo\":\"texto do contrato\",\
                 \"signatario\":\"Marina Duarte\",\"data\":\"2026-12-15\",\"chave\":\"segredo\"}";
    let resposta = nucleo::assinar_json(corpo).unwrap();
    assert!(resposta.contains("\"assinatura\""));
    assert!(!resposta.contains("segredo"), "a chave nunca volta na resposta");

    let registro = nucleo::assinar(
        "contrato.txt", b"texto do contrato", "Marina Duarte", "2026-12-15",
        b"segredo", 1, nucleo::GENESE,
    )
    .unwrap();
    let verificar = format!(
        "{{\"documento\":\"contrato.txt\",\"conteudo\":\"texto do contrato\",\
         \"signatario\":\"Marina Duarte\",\"data\":\"2026-12-15\",\"chave\":\"segredo\",\
         \"hash_documento\":\"{}\",\"assinatura\":\"{}\"}}",
        registro.hash_documento, registro.assinatura
    );
    assert!(nucleo::verificar_json(&verificar).unwrap().contains("\"valida\":true"));
    let adulterado = verificar.replace("texto do contrato", "texto adulterado");
    assert!(nucleo::verificar_json(&adulterado).unwrap().contains("\"valida\":false"));
}

fn pedir(porta: u16, requisicao: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    fluxo.write_all(requisicao.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let porta = 16430;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara643"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let resultado = (|| -> Result<(), String> {
        for _ in 0..50 {
            if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
        if !health.contains("{\"ok\":true,\"agente\":\"ara643\",\"porta\":6430}") {
            return Err(format!("health inesperado: {health}"));
        }
        let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
        if !demo.contains("\"assinaturas\": 3") {
            return Err("demo sem as 3 assinaturas".to_string());
        }
        let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
        if !pagina.contains("Livro de registro") || !pagina.contains("ICP-Brasil") {
            return Err("página sem o livro/aviso".to_string());
        }
        let corpo = "{\"documento\":\"contrato.txt\",\"conteudo\":\"texto\",\
                     \"signatario\":\"Marina\",\"data\":\"2026-12-15\",\"chave\":\"segredo\"}";
        let post = pedir(
            porta,
            &format!(
                "POST /api/assinar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\n\r\n{corpo}",
                corpo.len()
            ),
        );
        if !post.contains("200 OK") || !post.contains("\"assinatura\"") || post.contains("segredo") {
            return Err(format!("POST /api/assinar inesperado: {post}"));
        }
        Ok(())
    })();
    let _ = filho.kill();
    let _ = filho.wait();
    resultado.unwrap();
}
