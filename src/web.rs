//! Interface-objeto: livro de registro de cartório aberto, com pena,
//! tinteiro e lacre de cera vermelha.

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 643 — Assinatura Digital</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;color:#33261a;
background:radial-gradient(ellipse at 50% 30%,#5d4030,#3a2618 75%);min-height:100vh}
header{text-align:center;color:#f6ecd7;padding:20px 10px 4px}
h1{margin:0;font-size:34px;letter-spacing:1px}.sub{font-style:italic;margin:4px 0 0;color:#e3d3ae}
.livro{max-width:1060px;margin:16px auto 36px;display:grid;grid-template-columns:1fr 1fr;
background:linear-gradient(90deg,#f1e3c2,#fdf6df 48%,#e8d5a8 50%,#fdf6df 52%,#f1e3c2);
border:10px solid #6e2b20;border-radius:8px;box-shadow:0 18px 40px #000a;overflow:hidden}
@media(max-width:820px){.livro{grid-template-columns:1fr}}
.pagina{padding:24px 28px;background:repeating-linear-gradient(#0000 0 27px,#d8c49a55 27px 28px)}
.pagina h2{margin:0 0 6px;font-size:20px;border-bottom:2px solid #8e2f26;padding-bottom:6px}
.assento{position:relative;padding:10px 0 12px;border-bottom:1px dashed #b89b6a}
.assento b{font-size:16px}.meta{font-size:13px;color:#7a6750}
code{font-family:ui-monospace,monospace;font-size:11px;word-break:break-all}
.lacre{position:absolute;right:2px;top:8px;width:52px;height:52px;border-radius:50%;
background:radial-gradient(circle at 35% 32%,#c0392b,#8e2f26 60%,#641e16);
color:#f6ecd7;display:flex;align-items:center;justify-content:center;font-size:22px;
box-shadow:0 4px 8px #0006,inset 0 0 0 4px #0002;transform:rotate(-8deg)}
.cena{display:flex;align-items:flex-end;gap:14px;margin:14px 0 4px}
.tinteiro{width:58px;height:44px;background:linear-gradient(#2b2b33,#14141a);
border-radius:6px 6px 12px 12px;position:relative;box-shadow:0 5px 9px #0006}
.tinteiro::before{content:"";position:absolute;left:12px;right:12px;top:-7px;height:10px;
background:#0c0c10;border-radius:50%}
.pena{font-size:54px;transform:rotate(24deg);line-height:1}
label{display:block;font-size:14px;margin:10px 0 3px}
input,textarea{width:100%;font:inherit;font-size:14px;border:0;border-bottom:2px solid #b89b6a;
background:#fffdf455;padding:6px 4px;color:#33261a}
textarea{min-height:96px}
button{background:#8e2f26;color:#f6ecd7;border:0;border-radius:50%;width:92px;height:92px;
font:inherit;font-weight:bold;cursor:pointer;box-shadow:0 6px 12px #0007,inset 0 0 0 5px #0002;
transform:rotate(-6deg)}
button:hover{background:#a93226}
.aviso{background:#f9e8c9;border:2px dashed #8e2f26;border-radius:8px;padding:10px 14px;
font-size:14px;margin-top:16px}
#resultado{margin-top:14px;font-size:14px}
.nota{font-size:13px;color:#7a6750;font-style:italic}
</style></head><body>
<header><h1>Assinatura Digital</h1>
<p class="sub">ARA 643 · documentos assinados e arquivados sem papel — livro de registro local, 127.0.0.1:6430</p></header>
<main class="livro">
<section class="pagina">
<h2>Livro de registro — assentamentos da demo</h2>
<div id="assentos">abrindo o livro…</div>
<p class="nota" id="placar"></p>
<div class="aviso"><b>Honestidade de cartório:</b> a assinatura daqui é um
HMAC-SHA256 local — prova de integridade e autoria entre quem compartilha a
chave. <b>Não é ICP-Brasil nem certificado qualificado</b> e não tem validade
jurídica presumida.</div>
</section>
<section class="pagina">
<h2>Assinar um documento</h2>
<div class="cena"><div class="tinteiro" title="tinteiro"></div><div class="pena">🪶</div>
<p class="nota">molhe a pena, escreva e sele com o lacre. A chave nunca sai
desta máquina nem aparece na tela depois de digitada.</p></div>
<label>Nome do documento <input id="documento" value="contrato.txt"></label>
<label>Conteúdo do documento <textarea id="conteudo">Contrato de manutenção predial
Partes: Condomínio Aurora e Silva Manutenções ME
Vigência: 2026-12-15 a 2027-12-14
Valor mensal: R$ 4.800,00
</textarea></label>
<label>Signatário <input id="signatario" value="Marina Duarte"></label>
<label>Data <input id="data" value="2026-12-15"></label>
<label>Chave (segredo compartilhado) <input id="chave" type="password"
placeholder="••••••••" autocomplete="off"></label>
<p style="text-align:center"><button onclick="assinar()">SELAR<br>★</button></p>
<div id="resultado"></div>
</section>
</main>
<script>
const $=id=>document.getElementById(id);
fetch('/api/demo').then(r=>r.json()).then(d=>{
 $('assentos').innerHTML=d.livro.map(r=>`<div class="assento"><div class="lacre">★</div>
  <b>#${r.seq} · ${r.documento}</b><div class="meta">assinado por ${r.signatario} em ${r.data}</div>
  <div class="meta">hash do documento <code>${r.hash_documento.slice(0,24)}…</code></div>
  <div class="meta">assinatura <code>${r.assinatura.slice(0,24)}…</code></div></div>`).join('');
 $('placar').textContent=`${d.assinaturas} assinaturas · ${d.verificadas} verificadas · `+
  `cadeia ${d.cadeia_valida?'válida ✓':'QUEBRADA ✗'} · `+
  `adulteração de teste ${d.adulteracao_detectada?'detectada ✓':'NÃO detectada ✗'}`;
});
async function assinar(){
 const corpo={documento:$('documento').value,conteudo:$('conteudo').value,
  signatario:$('signatario').value,data:$('data').value,chave:$('chave').value};
 try{
  const resp=await fetch('/api/assinar',{method:'POST',
   headers:{'Content-Type':'application/json'},body:JSON.stringify(corpo)});
  const r=await resp.json();
  if(!resp.ok)throw new Error(r.erro||resp.status);
  const reg=r.registro;
  $('resultado').innerHTML=`<div class="assento"><div class="lacre">★</div>
   <b>Assentado: ${reg.documento}</b>
   <div class="meta">${reg.signatario} · ${reg.data} · chave ••••</div>
   <div class="meta">hash <code>${reg.hash_documento}</code></div>
   <div class="meta">assinatura <code>${reg.assinatura}</code></div></div>
   <p class="nota">${r.aviso}</p>`;
 }catch(e){$('resultado').innerHTML='<p class="nota">erro: '+e.message+'</p>'}
 $('chave').value='';
}
</script></body></html>
"#;
