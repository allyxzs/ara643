#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) com PIL.

Cena: livro de registro de cartório aberto sobre a mesa, assentamentos
pautados à esquerda, pena e tinteiro à direita; o lacre de cera
vermelha desce e sela a página — é o elemento animado. Dados reais da
demo (3 assinaturas, 3 verificadas, adulteração detectada).
"""
import os

from PIL import Image, ImageDraw, ImageFont

RAIZ = os.path.join(os.path.dirname(__file__), "..")
L, A = 820, 460


def fonte(tamanho, negrito=False):
    nomes = ["DejaVuSerif-Bold.ttf" if negrito else "DejaVuSerif.ttf",
             "DejaVuSans-Bold.ttf" if negrito else "DejaVuSans.ttf"]
    for nome in nomes:
        caminho = "/usr/share/fonts/truetype/dejavu/" + nome
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


ASSENTOS = [("#1 contrato.txt", "Marina Duarte · 2026-12-15"),
            ("#2 ata.txt", "Marina Duarte · 2026-12-15"),
            ("#3 recibo.txt", "Rui Almeida · 2026-12-15")]


def lacre(dr, cx, cy, raio):
    dr.ellipse([cx - raio, cy - raio, cx + raio, cy + raio], fill=(169, 50, 38),
               outline=(100, 30, 22), width=3)
    r2 = int(raio * 0.72)
    dr.ellipse([cx - r2, cy - r2, cx + r2, cy + r2], outline=(123, 36, 28), width=3)
    dr.text((cx, cy - raio // 2), "★", font=fonte(raio, True), fill=(246, 236, 215),
            anchor="ma")


def cena(t):
    """t em 0..1: descida do lacre sobre a página direita."""
    img = Image.new("RGB", (L, A), (58, 38, 24))
    dr = ImageDraw.Draw(img)
    dr.text((26, 16), "ARA 643 — Assinatura Digital", font=fonte(27, True),
            fill=(246, 236, 215))
    dr.text((26, 52), "3 assinaturas · 3 verificadas · cadeia válida · "
            "adulteração detectada · não é ICP-Brasil", font=fonte(15),
            fill=(227, 211, 174))
    # livro aberto
    dr.rounded_rectangle([70, 92, 750, 404], 8, fill=(110, 43, 32))
    dr.rectangle([86, 104, 404, 392], fill=(253, 246, 223))
    dr.rectangle([416, 104, 734, 392], fill=(253, 246, 223))
    dr.rectangle([404, 104, 416, 392], fill=(232, 213, 168))
    for pagina_x in (86, 416):
        for y in range(132, 392, 28):
            dr.line([(pagina_x + 14, y), (pagina_x + 304, y)],
                    fill=(216, 196, 154), width=1)
    dr.text((100, 112), "Livro de registro", font=fonte(17, True), fill=(51, 38, 26))
    y = 150
    for titulo, meta in ASSENTOS:
        dr.text((100, y), titulo, font=fonte(15, True), fill=(51, 38, 26))
        dr.text((100, y + 22), meta, font=fonte(13), fill=(122, 103, 80))
        lacre(dr, 362, y + 16, 24)
        y += 74
    # página direita: documento sendo assinado
    dr.text((430, 112), "Assinar documento", font=fonte(17, True), fill=(51, 38, 26))
    dr.text((430, 150), "contrato.txt", font=fonte(15, True), fill=(51, 38, 26))
    dr.text((430, 176), "hash 1ab28ef1ce22…", font=fonte(13), fill=(122, 103, 80))
    dr.text((430, 202), "assinatura 9365c1624f65…", font=fonte(13), fill=(122, 103, 80))
    dr.text((430, 228), "chave ••••", font=fonte(13), fill=(122, 103, 80))
    # tinteiro e pena
    dr.rounded_rectangle([640, 300, 706, 352], 8, fill=(43, 43, 51),
                         outline=(20, 20, 26), width=3)
    dr.ellipse([652, 288, 694, 306], fill=(12, 12, 16))
    dr.line([(688, 292), (742, 196)], fill=(246, 236, 215), width=5)
    dr.polygon([(742, 196), (716, 238), (736, 244)], fill=(246, 236, 215))
    # lacre descendo
    cx, cy = 520, int(150 + 168 * t)
    if t > 0.82:
        lacre(dr, 520, 330, 34)
    lacre(dr, cx, cy, 30)
    dr.text((26, 424), "127.0.0.1:6430 · nada sai da máquina", font=fonte(14),
            fill=(227, 211, 174))
    return img


def main():
    os.makedirs(os.path.join(RAIZ, "assets"), exist_ok=True)
    cena(1.0).save(os.path.join(RAIZ, "assets", "print.png"))
    quadros = [cena(i / 11) for i in range(12)]
    quadros[0].save(os.path.join(RAIZ, "assets", "demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=140, loop=0)
    print("print.png e demo.gif gerados (820x460, 12 quadros)")


if __name__ == "__main__":
    main()
