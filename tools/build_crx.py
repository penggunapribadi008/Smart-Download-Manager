#!/usr/bin/env python3
"""Bangun extension-store/SmartDownloadManager-Extension.crx (CRX3) dari extensions/chromium.

Jalankan ulang SETIAP kali isi extensions/chromium berubah, lalu commit file .crx hasilnya
(aplikasi menanamkan file itu saat dikompilasi). Kunci tanda tangan ada di
extension-store/extension-key.pem: jangan dihapus/diganti supaya ID ekstensi tetap sama.

Butuh: pip install cryptography
"""
import hashlib, io, os, struct, sys, zipfile
from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import padding, rsa

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "extensions", "chromium")
KEY = os.path.join(ROOT, "extension-store", "extension-key.pem")
OUT = os.path.join(ROOT, "extension-store", "SmartDownloadManager-Extension.crx")


def varint(n):
    b = bytearray()
    while True:
        c = n & 0x7F
        n >>= 7
        b.append(c | (0x80 if n else 0))
        if not n:
            return bytes(b)


def field(num, data):  # protobuf: wire type 2 (length-delimited)
    return varint((num << 3) | 2) + varint(len(data)) + data


def load_key():
    if os.path.exists(KEY):
        return serialization.load_pem_private_key(open(KEY, "rb").read(), password=None)
    k = rsa.generate_private_key(public_exponent=65537, key_size=2048)
    open(KEY, "wb").write(k.private_bytes(
        serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption()))
    return k


def build():
    zbuf = io.BytesIO()
    with zipfile.ZipFile(zbuf, "w", zipfile.ZIP_DEFLATED) as z:
        for name in sorted(os.listdir(SRC)):
            p = os.path.join(SRC, name)
            if os.path.isfile(p):
                z.write(p, name)
    zdata = zbuf.getvalue()

    key = load_key()
    pub = key.public_key().public_bytes(
        serialization.Encoding.DER, serialization.PublicFormat.SubjectPublicKeyInfo)
    crx_id = hashlib.sha256(pub).digest()[:16]
    signed_header = field(1, crx_id)                      # SignedData { crx_id }
    to_sign = b"CRX3 SignedData\x00" + struct.pack("<I", len(signed_header)) + signed_header + zdata
    sig = key.sign(to_sign, padding.PKCS1v15(), hashes.SHA256())
    proof = field(1, pub) + field(2, sig)                 # AsymmetricKeyProof
    header = field(2, proof) + field(10000, signed_header)  # CrxFileHeader
    crx = b"Cr24" + struct.pack("<II", 3, len(header)) + header + zdata
    open(OUT, "wb").write(crx)
    ext_id = "".join(chr(ord("a") + (b >> 4)) + chr(ord("a") + (b & 15)) for b in crx_id)
    print("OK", OUT, len(crx), "byte; ID ekstensi:", ext_id)


if __name__ == "__main__":
    build()
