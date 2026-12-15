//! Núcleo do ARA 643 — Assinatura Digital (local, sem papel).
//!
//! Assinatura local com HMAC-SHA256 (implementado do zero em
//! `sha256.rs`, só stdlib) sobre o hash do documento, com livro de
//! registro encadeado por hash: cada assentamento carrega o hash do
//! anterior, então apagar ou alterar uma linha quebra a cadeia.
//!
//! Honestidade: isto NÃO é assinatura ICP-Brasil nem certificado
//! qualificado — é uma prova local de integridade e autoria entre
//! quem compartilha a chave, sem validade jurídica presumida.

use crate::json;
use crate::sha256;

pub const VERSAO: &str = "1.0.0";
pub const GENESE: &str = "0000000000000000000000000000000000000000000000000000000000000000";
pub const AVISO: &str = "assinatura local HMAC-SHA256: prova de integridade/autoria \
entre quem tem a chave; NÃO é ICP-Brasil nem certificado qualificado";

#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    pub seq: usize,
    pub documento: String,
    pub hash_documento: String,
    pub signatario: String,
    pub data: String,
    pub assinatura: String,
    pub anterior: String,
    pub hash: String,
}

/// Texto canônico que entra no HMAC: amarra signatário, documento e data.
pub fn payload_canonico(signatario: &str, hash_documento: &str, data: &str) -> String {
    format!("ARA643/1\nsignatario={signatario}\ndocumento={hash_documento}\ndata={data}\n")
}

fn hash_registro(anterior: &str, seq: usize, documento: &str, hash_documento: &str,
                 signatario: &str, data: &str, assinatura: &str) -> String {
    let canonico = format!(
        "ARA643/livro\nseq={seq}\ndocumento={documento}\nhash_documento={hash_documento}\n\
         signatario={signatario}\ndata={data}\nassinatura={assinatura}\n"
    );
    sha256::sha256_hex(format!("{anterior}|{canonico}").as_bytes())
}

pub fn assinar(documento: &str, conteudo: &[u8], signatario: &str, data: &str,
               chave: &[u8], seq: usize, anterior: &str) -> Result<Registro, String> {
    if documento.trim().is_empty() {
        return Err("informe o nome do documento".to_string());
    }
    if signatario.trim().is_empty() {
        return Err("informe o signatário".to_string());
    }
    if data.trim().is_empty() {
        return Err("informe a data (AAAA-MM-DD)".to_string());
    }
    if chave.is_empty() {
        return Err("chave vazia: defina ARA643_CHAVE (ela nunca é impressa)".to_string());
    }
    let hash_documento = sha256::sha256_hex(conteudo);
    let assinatura = sha256::hmac_hex(
        chave,
        payload_canonico(signatario, &hash_documento, data).as_bytes(),
    );
    let hash = hash_registro(anterior, seq, documento, &hash_documento,
                             signatario, data, &assinatura);
    Ok(Registro {
        seq,
        documento: documento.to_string(),
        hash_documento,
        signatario: signatario.to_string(),
        data: data.to_string(),
        assinatura,
        anterior: anterior.to_string(),
        hash,
    })
}

pub fn registro_json(r: &Registro) -> String {
    format!(
        "{{\"seq\":{},\"documento\":{},\"hash_documento\":{},\"signatario\":{},\
         \"data\":{},\"assinatura\":{},\"anterior\":{},\"hash\":{}}}",
        r.seq,
        json::texto(&r.documento),
        json::texto(&r.hash_documento),
        json::texto(&r.signatario),
        json::texto(&r.data),
        json::texto(&r.assinatura),
        json::texto(&r.anterior),
        json::texto(&r.hash),
    )
}

pub fn parse_registro(linha: &str) -> Result<Registro, String> {
    let mapa = json::parse_objeto(linha)?;
    let texto = |chave: &str| -> Result<String, String> {
        mapa.get(chave)
            .and_then(|v| v.como_texto())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("registro sem campo {chave:?}"))
    };
    let seq = match mapa.get("seq") {
        Some(json::Valor::Numero(n)) if *n >= 1.0 => *n as usize,
        _ => return Err("registro sem campo \"seq\" válido".to_string()),
    };
    Ok(Registro {
        seq,
        documento: texto("documento")?,
        hash_documento: texto("hash_documento")?,
        signatario: texto("signatario")?,
        data: texto("data")?,
        assinatura: texto("assinatura")?,
        anterior: texto("anterior")?,
        hash: texto("hash")?,
    })
}

pub fn parse_livro(texto: &str) -> Result<Vec<Registro>, String> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
        .map(|(i, l)| parse_registro(l).map_err(|e| format!("linha {}: {e}", i + 1)))
        .collect()
}

/// Confere a cadeia do livro inteiro. Err(seq) = primeiro elo quebrado.
pub fn verificar_cadeia(livro: &[Registro]) -> Result<(), usize> {
    let mut anterior = GENESE.to_string();
    for (i, r) in livro.iter().enumerate() {
        if r.seq != i + 1 || r.anterior != anterior {
            return Err(r.seq);
        }
        let esperado = hash_registro(&anterior, r.seq, &r.documento, &r.hash_documento,
                                     &r.signatario, &r.data, &r.assinatura);
        if !sha256::igual_constante(&esperado, &r.hash) {
            return Err(r.seq);
        }
        anterior = r.hash.clone();
    }
    Ok(())
}

/// Confere um assentamento contra o documento e a chave:
/// integridade do arquivo + assinatura HMAC.
pub fn verificar_registro(r: &Registro, conteudo: &[u8], chave: &[u8]) -> Result<(), String> {
    let hash_atual = sha256::sha256_hex(conteudo);
    if !sha256::igual_constante(&hash_atual, &r.hash_documento) {
        return Err(format!(
            "documento alterado desde a assinatura (hash atual {}… ≠ registrado {}…)",
            &hash_atual[..12], &r.hash_documento[..12]
        ));
    }
    let esperada = sha256::hmac_hex(
        chave,
        payload_canonico(&r.signatario, &r.hash_documento, &r.data).as_bytes(),
    );
    if !sha256::igual_constante(&esperada, &r.assinatura) {
        return Err("assinatura não confere com esta chave (chave errada ou registro forjado)"
            .to_string());
    }
    Ok(())
}

/// Assina e anexa ao livro (em memória), devolvendo o novo assentamento.
pub fn assinar_no_livro(livro: &[Registro], documento: &str, conteudo: &[u8],
                        signatario: &str, data: &str, chave: &[u8])
                        -> Result<Registro, String> {
    verificar_cadeia(livro)
        .map_err(|seq| format!("livro com cadeia quebrada no registro #{seq}; não assino por cima"))?;
    let anterior = livro.last().map(|r| r.hash.as_str()).unwrap_or(GENESE);
    assinar(documento, conteudo, signatario, data, chave, livro.len() + 1, anterior)
}

// --------------------------------------------------------------------- demo
pub const CHAVE_DEMO: &str = "chave-de-demonstracao";
pub const DOC_CONTRATO: &str = "Contrato de manutenção predial\n\
Partes: Condomínio Aurora e Silva Manutenções ME\n\
Vigência: 2026-12-15 a 2027-12-14\nValor mensal: R$ 4.800,00\n";
pub const DOC_ATA: &str = "Ata da reunião de 15/12/2026\n\
Pauta: orçamento de 2027 aprovado por unanimidade.\n";
pub const DOC_RECIBO: &str = "Recibo nº 1042\nRecebido de Ana Souza: R$ 1.250,00\n\
Referente a: primeira parcela do curso.\n";

pub fn livro_demo() -> Vec<Registro> {
    let chave = CHAVE_DEMO.as_bytes();
    let mut livro = Vec::new();
    for (doc, conteudo, quem, data) in [
        ("contrato.txt", DOC_CONTRATO, "Marina Duarte", "2026-12-15"),
        ("ata.txt", DOC_ATA, "Marina Duarte", "2026-12-15"),
        ("recibo.txt", DOC_RECIBO, "Rui Almeida", "2026-12-15"),
    ] {
        let r = assinar_no_livro(&livro, doc, conteudo.as_bytes(), quem, data, chave)
            .expect("demo válida");
        livro.push(r);
    }
    livro
}

pub fn demo() -> String {
    let livro = livro_demo();
    let chave = CHAVE_DEMO.as_bytes();
    let documentos = [DOC_CONTRATO, DOC_ATA, DOC_RECIBO];
    let verificadas = livro
        .iter()
        .zip(documentos)
        .filter(|(r, doc)| verificar_registro(r, doc.as_bytes(), chave).is_ok())
        .count();
    let adulterado = DOC_CONTRATO.replace("4.800", "9.800");
    let adulteracao_detectada =
        verificar_registro(&livro[0], adulterado.as_bytes(), chave).is_err();
    let registros: Vec<String> = livro.iter().map(registro_json).collect();
    format!(
        "{{\n  \"simulacao\": \"simulação local com documentos fictícios e chave de \
         demonstração (••••); nada foi assinado de verdade\",\n  \"aviso\": {},\n  \
         \"assinaturas\": {},\n  \"verificadas\": {},\n  \"cadeia_valida\": {},\n  \
         \"adulteracao_detectada\": {},\n  \"livro\": [\n    {}\n  ]\n}}",
        json::texto(AVISO),
        livro.len(),
        verificadas,
        verificar_cadeia(&livro).is_ok(),
        adulteracao_detectada,
        registros.join(",\n    ")
    )
}

/// POST /api/assinar e /api/verificar: JSON plano de entrada.
pub fn assinar_json(corpo: &str) -> Result<String, String> {
    let mapa = json::parse_objeto(corpo)?;
    let campo = |nome: &str| -> Result<String, String> {
        mapa.get(nome)
            .and_then(|v| v.como_texto())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("campo {nome:?} obrigatório"))
    };
    let registro = assinar(
        &campo("documento")?,
        campo("conteudo")?.as_bytes(),
        &campo("signatario")?,
        &campo("data")?,
        campo("chave")?.as_bytes(),
        1,
        GENESE,
    )?;
    Ok(format!(
        "{{\"registro\":{},\"aviso\":{}}}",
        registro_json(&registro),
        json::texto(AVISO)
    ))
}

pub fn verificar_json(corpo: &str) -> Result<String, String> {
    let mapa = json::parse_objeto(corpo)?;
    let campo = |nome: &str| -> Result<String, String> {
        mapa.get(nome)
            .and_then(|v| v.como_texto())
            .map(|s| s.to_string())
            .ok_or_else(|| format!("campo {nome:?} obrigatório"))
    };
    let registro = Registro {
        seq: 1,
        documento: campo("documento")?,
        hash_documento: campo("hash_documento")?,
        signatario: campo("signatario")?,
        data: campo("data")?,
        assinatura: campo("assinatura")?,
        anterior: GENESE.to_string(),
        hash: String::new(),
    };
    match verificar_registro(&registro, campo("conteudo")?.as_bytes(),
                             campo("chave")?.as_bytes()) {
        Ok(()) => Ok("{\"valida\":true,\"detalhe\":\"documento íntegro e assinatura confere\"}"
            .to_string()),
        Err(motivo) => Ok(format!(
            "{{\"valida\":false,\"detalhe\":{}}}",
            json::texto(&motivo)
        )),
    }
}
