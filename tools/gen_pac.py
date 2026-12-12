#!/usr/bin/env python3
"""重新生成 cw32l010-pac（svd2pac）并修正 crate 元数据。

用法：  python tools/gen_pac.py
依赖：  cargo install svd2pac          (本项目使用 v0.8.0)
        rustup component add rustfmt  (svd2pac 生成后自动格式化)

SVD 来源：官方标准外设库
  docs/CW32L010_StandardPeripheralLib_V1.0.9.zip
    -> IDEsupport/MDK/WHXY.CW32L010_DFP/SVD/CW32L010.svd
"""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SVD = ROOT / "svd" / "CW32L010.svd"
OUT = ROOT / "cw32l010-pac"
LICENSE = ROOT / "LICENSE-MIT"

METADATA = {
    "version": '"0.1.0"',
    "authors": '["cw32l010-rs contributors"]',
    "rust-version": '"1.70"',
    "description": '"Peripheral access crate for the WHXY CW32L010, generated from the vendor SVD with svd2pac"',
    "keywords": '["no_std", "embedded", "cortex-m", "cw32l010"]',
    "categories": '["embedded", "hardware-support", "no-std", "no-std::no-alloc"]',
}


def run(cmd: list[str]) -> None:
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=ROOT, check=True)


def patch_metadata() -> None:
    cargo = OUT / "Cargo.toml"
    text = cargo.read_text(encoding="utf-8")
    for key, value in METADATA.items():
        text, n = re.subn(
            rf"^{re.escape(key)}\s*=.*$",
            f"{key} = {value}",
            text,
            count=1,
            flags=re.MULTILINE,
        )
        if n != 1:
            raise RuntimeError(f"cannot patch {key} in generated Cargo.toml")
    cargo.write_text(text, encoding="utf-8")
    print("patched", cargo)


def main() -> int:
    if not SVD.is_file():
        print(f"missing SVD: {SVD}", file=sys.stderr)
        return 1
    if shutil.which("svd2pac") is None:
        print("svd2pac not found: cargo install svd2pac", file=sys.stderr)
        return 1
    if OUT.exists():
        shutil.rmtree(OUT)
    run(
        [
            "svd2pac",
            "--target",
            "cortex-m",
            "--package-name",
            "cw32l010-pac",
            "--license-file",
            str(LICENSE),
            "--svd-validation-level",
            "weak",
            str(SVD.relative_to(ROOT)),
            str(OUT.relative_to(ROOT)),
        ]
    )
    patch_metadata()
    run(["cargo", "check", "-p", "cw32l010-pac", "--features", "cw32l010-pac/rt", "--target", "thumbv6m-none-eabi"])
    print("PAC generated successfully.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
