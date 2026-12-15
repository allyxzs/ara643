//! JSON mínimo (só stdlib): objetos planos de string/bool/número e escape.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Bool(bool),
    Numero(f64),
}

impl Valor {
    pub fn como_texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Analisa um objeto JSON plano: {"k":"v","n":1,"b":true}. Erro descritivo.
pub fn parse_objeto(linha: &str) -> Result<BTreeMap<String, Valor>, String> {
    let chars: Vec<char> = linha.trim().chars().collect();
    let mut i = 0usize;
    macro_rules! pular {
        () => {
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
        };
    }
    let ler_string = |i: &mut usize| -> Result<String, String> {
        if *i >= chars.len() || chars[*i] != '"' {
            return Err(format!("esperava string na posição {}", *i));
        }
        *i += 1;
        let mut s = String::new();
        while *i < chars.len() {
            match chars[*i] {
                '"' => {
                    *i += 1;
                    return Ok(s);
                }
                '\\' => {
                    *i += 1;
                    if *i >= chars.len() {
                        break;
                    }
                    match chars[*i] {
                        'n' => s.push('\n'),
                        'r' => s.push('\r'),
                        't' => s.push('\t'),
                        'u' => {
                            let hex: String = chars[*i + 1..(*i + 5).min(chars.len())]
                                .iter()
                                .collect();
                            let codigo = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(codigo).unwrap_or('\u{fffd}'));
                            *i += 4;
                        }
                        outro => s.push(outro),
                    }
                    *i += 1;
                }
                c => {
                    s.push(c);
                    *i += 1;
                }
            }
        }
        Err("string sem fechamento".to_string())
    };

    pular!();
    if i >= chars.len() || chars[i] != '{' {
        return Err("esperava '{' no início do objeto JSON".to_string());
    }
    i += 1;
    let mut mapa = BTreeMap::new();
    pular!();
    if i < chars.len() && chars[i] == '}' {
        return Ok(mapa);
    }
    loop {
        pular!();
        let chave = ler_string(&mut i)?;
        pular!();
        if i >= chars.len() || chars[i] != ':' {
            return Err(format!("esperava ':' depois de {chave:?}"));
        }
        i += 1;
        pular!();
        if i >= chars.len() {
            return Err("objeto JSON truncado".to_string());
        }
        let valor = match chars[i] {
            '"' => Valor::Texto(ler_string(&mut i)?),
            't' if chars[i..].starts_with(&['t', 'r', 'u', 'e']) => {
                i += 4;
                Valor::Bool(true)
            }
            'f' if chars[i..].starts_with(&['f', 'a', 'l', 's', 'e']) => {
                i += 5;
                Valor::Bool(false)
            }
            _ => {
                let inicio = i;
                while i < chars.len()
                    && (chars[i].is_ascii_digit() || "-+.eE".contains(chars[i]))
                {
                    i += 1;
                }
                let numero: String = chars[inicio..i].iter().collect();
                Valor::Numero(
                    numero
                        .parse()
                        .map_err(|_| format!("valor inválido: {numero:?}"))?,
                )
            }
        };
        mapa.insert(chave, valor);
        pular!();
        match chars.get(i) {
            Some(',') => i += 1,
            Some('}') => {
                i += 1;
                break;
            }
            _ => return Err("esperava ',' ou '}' no objeto JSON".to_string()),
        }
    }
    pular!();
    if i != chars.len() {
        return Err("lixo depois do objeto JSON".to_string());
    }
    Ok(mapa)
}
