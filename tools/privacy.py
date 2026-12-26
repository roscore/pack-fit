"""Fail closed on missing output, suspicious source names and private markers."""
from pathlib import Path
import os
import re
import subprocess
import sys

# Inspect bytes so that a NUL or a non-UTF-8 file cannot hide a marker.
PATTERNS = {
    "local path": rb"""(?ix)
        [a-z]:(?:\\{1,2}|/(?!/))[\w.\x80-\xff$ -]+(?:[/\\]|\.\w{1,10}\b) | file:/{2} | \\\\[a-z0-9_.-]+\\[a-z0-9_.-]+\\ |
        /(?:users|home|root|tmp|private|mnt|media|opt|var|etc|usr|srv|volumes|
        workspace|workspaces|runner|builds|projects|repos|appdata|documents|downloads|
        desktop|\.cargo|\.rustup|program[ ]files|[a-z]/users)[/\\] |
        (?:^|[\s"'=])/(?!pack-fit/)[\w.-]+/[\w.-]+
    """,
    "email": rb"(?i)[\w.+-]+@[\w.-]+\.[a-z]{2,}",
    "phone or identity number": rb"""(?x)(?<![\w])
        (?: (?:\+82[-. ]?|0)1[016789][-. ]?\d{3,4}[-. ]?\d{4} |
        \+?\d{1,3}[-. ]\d{2,3}[-. ]\d{3,4}[-. ]\d{4} |
        \d{3}-\d{3}-\d{4} | \d{6}-[1-4]\d{6} | \d{3}-\d{2}-\d{4} )
        (?![\w])""",
    "personal metadata": rb"(?i)\b(?:full[_ -]?name|personal[_ -]?address|phone[_ -]?number|user[_ -]?name|author[_ -]?email)\s*[:=]\s*[\x22']?[\w@.-]{3,}",
    "credential": rb"""(?ix)
        (?: gh[pousr]_ | github_pat_ | sk-(?:proj-)? | xox[baprs]- | glpat- )[a-z0-9_-]{12,} |
        (?:AKIA|ASIA)[A-Z0-9]{16} | AIza[0-9A-Z_-]{35} |
        -----BEGIN[ A-Z]*PRIVATE[ ]KEY----- |
        \bBearer\s+[\w./+=-]{8,} | \beyJ[\w-]+\.[\w-]+\.[\w-]+ |
        \b(?:[\w-]+[_-])?(?:secret|token|password|passwd|api[_-]?key|private[_-]?key|
        access[_-]?key(?:_id)?|client[_-]?secret|credential|auth[_-]?key)
        ["']?\s*[:=]\s*["']?[^\s"'$(){}]{4,}
    """,
    "unapproved URL": rb"(?i)(?:https?|wss?|ftp)://(?!(?:github\.com|(?:www\.)?(?:iata\.org|icao\.int))/)",
}
CHECKS = {key: re.compile(value) for key, value in PATTERNS.items()}
BLOCKED = re.compile(r"(?i)^(?:claude\.md|task.*\.md|\.env(?:\..*)?|id_(?:rsa|ed25519)|.*\.(?:key|pem|p12|pfx)|credentials\.json)$")


def inspect(path, data):
    if any(BLOCKED.fullmatch(part) for part in path.parts):
        return "forbidden filename"
    for label, pattern in CHECKS.items():
        if pattern.search(data):
            return label
    return None


def probe():
    samples = [
        ("nested/" + "CLAUDE" + ".md", b""),
        ("TASK" + "-local.md", b""),
        ("notes", b"name" + b"@" + b"mail.invalid"),
        ("notes", b"gh" + b"p_" + b"A" * 32),
        ("notes", b"api_key" + b"=private-value"),
        ("notes", b"010" + b"-1234" + b"-5678"),
        ("notes", b"https:" + b"//unapproved.invalid"),
        ("loader.js", b"D:" + bytes([92, 92]) + b"work" + bytes([92, 92]) + b"src"),
        ("loader.js", b"/" + b"home/" + b"fixture/code"),
        ("app.wasm", bytes([0]) + b"D:" + bytes([92]) + b"work" + bytes([92]) + b"src"),
    ]
    for name, data in samples:
        if not inspect(Path(name), data):
            raise SystemExit("privacy probe failed")
    print(f"privacy: rejected {len(samples)} synthetic fixtures")


def main():
    probe()
    names = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"])
    sources = {Path(os.fsdecode(n)) for n in names.split(b"\0") if n}
    output = {p for p in Path("dist").rglob("*") if p.is_file()}
    for name in ("pack-fit_bg.wasm", "pack-fit.js", "boot.js", "index.html"):
        if Path("dist", name) not in output or not Path("dist", name).stat().st_size:
            raise SystemExit("missing release asset: " + name)
    errors = 0
    for path in sorted(sources | output):
        if path.is_symlink() or not path.is_file():
            issue = "unreadable or symbolic path"
        else:
            data = path.read_bytes()
            if path.as_posix() == ".github/workflows/pages.yml":
                # The Pages OIDC permission is a scope, never a token value.
                data = re.sub(rb"(?m)^ +id-token: (write|read|none)\r?$", b"", data)
            if path.suffix == ".sh":
                data = data.removeprefix(b"#!"+b"/"+b"usr/bin/env bash")
            if path.suffix.lower() in (".gif", ".png"):
                # Ignore random short byte sequences in compressed data.
                data = b"\n".join(re.findall(rb"[\x20-\x7e]{10,}", data))
            issue = inspect(path, path.as_posix().encode() + b"\n" + data)
        if issue:
            print(f"{path}: {issue}", file=sys.stderr)
            errors += 1
    if errors:
        raise SystemExit(1)
    print(f"privacy: {len(sources)} sources and {len(output)} build files clean")


if __name__ == "__main__":
    main()
