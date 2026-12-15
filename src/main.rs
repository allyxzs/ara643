//! ARA 643 — Assinatura Digital (CLI + servidor local 127.0.0.1:6430).

use ara643::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 643 Assinatura Digital — documentos assinados e arquivados sem papel.

Uso: ara643 <comando> [opções]

Comandos:
  demo                          demonstração offline (simulação local rotulada)
  assinar ARQUIVO --signatario NOME [--data AAAA-MM-DD] [--livro LIVRO.jsonl]
                                assina o arquivo e anexa ao livro de registro
                                (padrão: livro-ara643.jsonl); a chave vem de
                                $ARA643_CHAVE e nunca é impressa (••••)
  verificar ARQUIVO LIVRO.jsonl confere a cadeia do livro e as assinaturas
                                deste documento (integridade + HMAC)
  livro LIVRO.jsonl             lista os assentamentos do livro
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             livro de cartório em 127.0.0.1:6430
  --version / --help

Honestidade: assinatura local HMAC-SHA256, prova de integridade/autoria
entre quem tem a chave. NÃO é ICP-Brasil nem certificado qualificado.
Demo, testes e CI são 100% offline; nenhuma rede em nenhum comando.
";

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn chave() -> Result<Vec<u8>, String> {
    match std::env::var("ARA643_CHAVE") {
        Ok(c) if !c.is_empty() => Ok(c.into_bytes()),
        _ => Err("defina a chave em $ARA643_CHAVE (ela nunca é impressa)".to_string()),
    }
}

fn nome_documento(caminho: &str) -> String {
    std::path::Path::new(caminho)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| caminho.to_string())
}

fn ler_livro(caminho: &str) -> Result<Vec<nucleo::Registro>, String> {
    match std::fs::read_to_string(caminho) {
        Ok(texto) => nucleo::parse_livro(&texto),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("não li o livro {caminho}: {e}")),
    }
}

fn assinar(args: &[String]) -> Result<(), String> {
    let caminho = args.first().ok_or("informe o arquivo a assinar")?;
    let signatario = opcao(args, "--signatario").ok_or("informe --signatario NOME")?;
    let data = opcao(args, "--data").unwrap_or_else(|| "2026-12-15".to_string());
    let livro_caminho = opcao(args, "--livro").unwrap_or_else(|| "livro-ara643.jsonl".to_string());
    let conteudo = std::fs::read(caminho).map_err(|e| format!("não li {caminho}: {e}"))?;
    let livro = ler_livro(&livro_caminho)?;
    let registro = nucleo::assinar_no_livro(
        &livro,
        &nome_documento(caminho),
        &conteudo,
        &signatario,
        &data,
        &chave()?,
    )?;
    let mut arquivo = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&livro_caminho)
        .map_err(|e| format!("não abri o livro {livro_caminho}: {e}"))?;
    writeln!(arquivo, "{}", nucleo::registro_json(&registro)).map_err(|e| e.to_string())?;
    println!(
        "assentado #{}: {} assinado por {} em {} (chave ••••)",
        registro.seq, registro.documento, registro.signatario, registro.data
    );
    println!("  hash do documento: {}", registro.hash_documento);
    println!("  assinatura HMAC:   {}", registro.assinatura);
    println!("  livro: {livro_caminho} · {}", nucleo::AVISO);
    Ok(())
}

fn verificar(args: &[String]) -> Result<(), String> {
    let caminho = args.first().ok_or("informe o arquivo")?;
    let livro_caminho = args.get(1).ok_or("informe o livro .jsonl")?;
    let conteudo = std::fs::read(caminho).map_err(|e| format!("não li {caminho}: {e}"))?;
    let livro = ler_livro(livro_caminho)?;
    if livro.is_empty() {
        return Err(format!("livro {livro_caminho} vazio ou inexistente"));
    }
    nucleo::verificar_cadeia(&livro)
        .map_err(|seq| format!("cadeia do livro QUEBRADA no registro #{seq}"))?;
    println!("cadeia do livro válida ({} assentamentos)", livro.len());
    let nome = nome_documento(caminho);
    let do_documento: Vec<_> = livro.iter().filter(|r| r.documento == nome).collect();
    if do_documento.is_empty() {
        return Err(format!("nenhum assentamento para {nome} neste livro"));
    }
    let chave = chave()?;
    for r in &do_documento {
        nucleo::verificar_registro(r, &conteudo, &chave)
            .map_err(|e| format!("#{} {}: {e}", r.seq, r.documento))?;
        println!(
            "#{} {} · {} · {} — íntegro, assinatura confere (chave ••••)",
            r.seq, r.documento, r.signatario, r.data
        );
    }
    Ok(())
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    let json_ok = |fluxo: &mut TcpStream, corpo: &str| {
        responder(fluxo, "200 OK", "application/json; charset=utf-8", corpo)
    };
    let json_erro = |fluxo: &mut TcpStream, e: &str| {
        responder(
            fluxo,
            "400 Bad Request",
            "application/json; charset=utf-8",
            &format!("{{\"erro\":{}}}", json::texto(e)),
        )
    };
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => json_ok(
            &mut fluxo,
            "{\"ok\":true,\"agente\":\"ara643\",\"porta\":6430}",
        ),
        ("GET", "/api/demo") => json_ok(&mut fluxo, &nucleo::demo()),
        ("POST", "/api/assinar") => match nucleo::assinar_json(&corpo) {
            Ok(r) => json_ok(&mut fluxo, &r),
            Err(e) => json_erro(&mut fluxo, &e),
        },
        ("POST", "/api/verificar") => match nucleo::verificar_json(&corpo) {
            Ok(r) => json_ok(&mut fluxo, &r),
            Err(e) => json_erro(&mut fluxo, &e),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 643 Assinatura Digital em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara643 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "assinar" => assinar(resto),
        "verificar" => verificar(resto),
        "livro" => {
            let caminho = resto.first().ok_or("informe o livro .jsonl")?;
            let livro = ler_livro(caminho)?;
            for r in &livro {
                println!(
                    "#{} {} · {} · {} · hash {}… · assinatura {}…",
                    r.seq,
                    r.documento,
                    r.signatario,
                    r.data,
                    &r.hash_documento[..12],
                    &r.assinatura[..12]
                );
            }
            match nucleo::verificar_cadeia(&livro) {
                Ok(()) => println!("cadeia válida ({} assentamentos)", livro.len()),
                Err(seq) => return Err(format!("cadeia QUEBRADA no registro #{seq}")),
            }
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(6430);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
