# ARA 643 — Assinatura Digital

![Demonstração do ARA 643](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: livro de registro de cartório com lacre de cera vermelha">

**Documentos assinados e arquivados sem papel — o livro de registro do
cartório, com pena, tinteiro e lacre de cera, dentro da sua máquina.**

O ARA 643 assina documentos locais com **HMAC-SHA256 implementado do
zero** (só biblioteca padrão do Rust, nenhuma crate externa; os testes
conferem os vetores oficiais do FIPS 180-4 e da RFC 4231) e assenta
cada assinatura num **livro de registro encadeado por hash**: cada
linha carrega o hash da anterior, então apagar ou alterar um
assentamento antigo quebra a cadeia. Verificar um documento confere a
integridade do arquivo e a assinatura com a sua chave.

> **Honestidade de cartório:** isto **não é assinatura ICP-Brasil nem
> certificado qualificado** e não tem validade jurídica presumida. É
> uma prova local de integridade e autoria entre quem compartilha a
> chave — quem tem a chave assina e verifica; quem não tem, não forja
> nem confere. Para assinatura com valor legal, procure um certificado
> ICP-Brasil ou uma plataforma reconhecida.

## O que ele faz

- **Assinatura HMAC-SHA256** sobre um texto canônico que amarra
  signatário, hash SHA-256 do documento e data.
- **Livro de registro (JSONL)** — cada assentamento tem sequência,
  documento, hash, signatário, data, assinatura e o hash do
  assentamento anterior; a cadeia inteira é verificável.
- **Verificação completa** — integridade do arquivo (documento
  alterado depois de assinado é detectado), assinatura com a chave
  (comparação em tempo constante) e cadeia do livro.
- **Chave sob seu controle** — vem de `$ARA643_CHAVE` (ou do campo da
  interface), nunca é impressa, gravada ou devolvida: só aparece como
  `••••`.
- **Recusa assinar por cima** de livro com a cadeia quebrada.

## Demonstração (valores conferidos)

```console
$ ./bin/ara643 demo
```

A demo embutida (simulação local com documentos fictícios e chave de
demonstração) assenta **3 assinaturas** no livro — `contrato.txt` e
`ata.txt` por Marina Duarte, `recibo.txt` por Rui Almeida, todas em
2026-12-15 —, **verifica as 3**, confirma a **cadeia válida** e mostra
que trocar o valor do contrato de R$ 4.800 para R$ 9.800 é
**detectado** na verificação (`adulteracao_detectada: true`).

![Interface: livro de registro de cartório com lacre de cera](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem dependências externas.

```bash
./bin/ara643 demo                                            # simulação local offline
export ARA643_CHAVE='sua-chave-secreta'                      # nunca é impressa
./bin/ara643 assinar exemplo/contrato.txt --signatario "Marina Duarte" --data 2026-12-15
./bin/ara643 verificar exemplo/contrato.txt livro-ara643.jsonl
./bin/ara643 livro livro-ara643.jsonl                        # lista os assentamentos
ARA643_CHAVE=chave-de-exemplo ./bin/ara643 verificar exemplo/contrato.txt exemplo/livro.jsonl
./bin/ara643 grafico                                         # regenera assets/grafico.svg
./bin/ara643 serve                                           # http://127.0.0.1:6430
./bin/ara643 --version
```

O livro de exemplo (`exemplo/livro.jsonl`, com `contrato.txt` e
`ata.txt`) foi assentado com a chave pública `chave-de-exemplo`, só
para você conferir o fluxo de verificação. `exemplo/pedido-assinatura.json`
mostra o corpo aceito pelo `POST /api/assinar`.

## Interface web

`./bin/ara643 serve` abre o livro de cartório em
**http://127.0.0.1:6430** (somente localhost): à esquerda, os
assentamentos da demo com lacre de cera; à direita, pena e tinteiro
para assinar um documento colado na página — o botão-lacre devolve hash
e assinatura, e a chave digitada é apagada do campo em seguida.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara643","porta":6430}` |
| `GET /api/demo` | o livro da demo (simulação local) |
| `POST /api/assinar` | `{documento, conteudo, signatario, data, chave}` → assentamento |
| `POST /api/verificar` | os mesmos campos + `hash_documento` e `assinatura` → `{valida, detalhe}` |

## Testes

```bash
make test    # cargo test: vetores SHA-256/HMAC, cadeia, adulteração, servidor
make check   # testes + grafico byte a byte
```

## Privacidade

Local e privado por construção: documentos e livro são lidos e
gravados no seu disco, a interface escuta só em `127.0.0.1` e não há
nenhum caminho de rede no código. A chave nunca sai da máquina, nunca
é impressa e não fica gravada no livro. Sem contas, sem telemetria,
sem nuvem.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
