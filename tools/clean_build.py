"""Remove build roots in Rust source locations without shifting data offsets."""
from base64 import b64encode
from hashlib import sha384
from pathlib import Path
import os
import re


def sri(data):
    return b64encode(sha384(data).digest())


stage = Path(os.environ["TRUNK_STAGING_DIR"])
page = stage / "index.html"
html = page.read_bytes()
for file in (stage / "pack-fit_bg.wasm", stage / "pack-fit.js"):
    before = data = file.read_bytes()
    if file.suffix == ".wasm":
        roots = {Path.home(), Path.cwd(), Path.home() / ".cargo", Path.home() / ".rustup"}
        roots.update(Path(os.environ[k]) for k in ("RUSTUP_HOME", "CARGO_HOME") if k in os.environ)
        for root in list(roots):
            roots.add(root.resolve())
        for root in sorted(roots, key=lambda p: -len(str(p))):
            for prefix in (str(root), root.as_posix()):
                raw = prefix.encode()
                if len(raw) > 2:
                    for separator in (b"/", bytes([92])):
                        data = data.replace(raw + separator, b"_" * (len(raw) + 1))
        # Also flatten the compiler's virtual source roots.
        data = re.sub(rb"/(rustc|cargo)/(?=[0-9a-f]{40}/|registry/)", rb"_\1_", data)
        assert len(data) == len(before)
    else:
        data = re.sub(rb"(?m)^ *// https?://[^\r\n]*", b"", data)
    assert sri(before) in html
    html = html.replace(sri(before), sri(data))
    file.write_bytes(data)
page.write_bytes(html)
