# Changelog

## 1.0.0 — 2026-12-15

- Primeira versão do ARA 643 Assinatura Digital: assinatura local com
  HMAC-SHA256 implementado do zero (só stdlib, vetores FIPS/RFC nos
  testes), verificação de integridade, livro de registro encadeado
  por hash e interface web em 127.0.0.1:6430 (livro de cartório com
  pena, tinteiro e lacre de cera).
- Honestidade explícita: não é ICP-Brasil nem certificado qualificado.
- Demo e testes 100% offline (simulação local rotulada); chave sempre
  mascarada (••••) e nunca impressa.
