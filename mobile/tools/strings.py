#!/usr/bin/env python3
"""The phone apps' texts, from the desktop app's translations and mobile/strings.

    python3 mobile/tools/strings.py          # writes both apps' files
    python3 mobile/tools/strings.py --check  # fails if they are out of date

Writes mobile/ios/Spin/Resources/{Localizable,InfoPlist}.xcstrings and
mobile/android/app/src/main/res/values*/strings.xml, which are kept in Git so that a build
needs no Python.
"""

import json
import re
import sys
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parents[2]
SHARED = ROOT / "locales"
OWN = ROOT / "mobile/strings"
IOS = ROOT / "mobile/ios/Spin/Resources"
ANDROID = ROOT / "mobile/android/app/src/main/res"
BASE = "en-US"
PARAM = re.compile(r"\{ ?\$(\w+) ?\}")


def fluent(path):
    """The messages of a Fluent file, as far as the phones need them: one text each."""
    out, name = {}, None
    for line in path.read_text(encoding="utf-8").splitlines():
        start = re.match(r"([a-zA-Z][\w-]*)\s*=\s*(.*)$", line)
        if start:
            name = start[1]
            out[name] = start[2].strip()
        elif name and line[:1] in (" ", "\t") and line.strip():
            out[name] = (out[name] + "\n" + line.strip()).strip()
        elif line.strip():
            name = None
    return out


def usable(text):
    """Whether what's left of a text without its parameters is plain."""
    return bool(text) and not re.search(r"[{}]", PARAM.sub("", text))


def languages():
    shared = dict(
        line.split(" = ", 1)
        for line in (OWN / "from-desktop.txt").read_text(encoding="utf-8").splitlines()
        if line and not line.startswith("#")
    )
    out = {}
    for folder in sorted(SHARED.iterdir()):
        if not folder.is_dir():
            continue
        desktop = {}
        for file in sorted(folder.glob("*.ftl")):
            desktop.update(fluent(file))
        texts = {name: desktop[id] for name, id in shared.items() if usable(desktop.get(id))}
        own = OWN / f"{folder.name}.ftl"
        if own.exists():
            mine = fluent(own)
            bad = [n for n, t in mine.items() if not usable(t)]
            if bad:
                sys.exit(f"{own}: only plain texts work here: {', '.join(bad)}")
            twice = mine.keys() & texts.keys()
            if twice:
                sys.exit(f"{own}: the desktop app has these now, remove them: {', '.join(sorted(twice))}")
            texts.update(mine)
        out[folder.name] = texts
    missing = [n for n in shared if n not in out[BASE]]
    if missing:
        sys.exit(f"from-desktop.txt: no plain en-US text for {', '.join(missing)}")
    order = {name: params(text) for name, text in out[BASE].items()}
    for language, texts in out.items():
        for name, text in list(texts.items()):
            if name not in order:
                sys.exit(f"{language}: {name} isn't in {BASE}")
            if not set(params(text)) <= set(order[name]):
                print(f"{language}: {name} has other parameters, left out", file=sys.stderr)
                del texts[name]
    return out, order


def params(text):
    return list(dict.fromkeys(PARAM.findall(text)))


def placed(text, order, spec):
    """`text` with its parameters by position, in the order English has them."""
    if not order:
        return text
    return PARAM.sub(lambda m: f"%{order.index(m[1]) + 1}${spec}", text.replace("%", "%%"))


def ios(texts, order):
    base = BASE.split("-")[0]

    def catalog(names):
        strings = {}
        for name in sorted(names):
            strings[name] = {
                "extractionState": "manual",
                "localizations": {
                    apple(language): {"stringUnit": {"state": "translated", "value": placed(t[name], order[name], "@")}}
                    for language, t in texts.items()
                    if name in t
                },
            }
        return {"sourceLanguage": base, "strings": strings, "version": "1.0"}

    info = catalog(["mic_reason"])
    info["strings"] = {"NSMicrophoneUsageDescription": info["strings"]["mic_reason"]}
    dump = lambda c: json.dumps(c, ensure_ascii=False, indent=2) + "\n"
    return {IOS / "Localizable.xcstrings": dump(catalog(order)), IOS / "InfoPlist.xcstrings": dump(info)}


def apple(language):
    return {BASE: "en", "id-ID": "id", "zh-CN": "zh-Hans", "zh-TW": "zh-Hant"}.get(language, short(language))


def short(language):
    """`fr-FR` as `fr`, so that it serves every France; a region that changes the text stays."""
    lang, _, region = language.partition("-")
    return language if language in ("pt-BR", "pt-PT", "zh-CN", "zh-TW", "es-419", "en-GB") else lang


def android(texts, order):
    out = {}
    for language, t in texts.items():
        if language == BASE:
            folder = "values"
        else:
            lang, _, region = short(language).partition("-")
            # Android looks for these two by the codes they had once.
            lang = {"id": "in", "he": "iw"}.get(lang, lang)
            folder = f"values-{lang}" if not region else f"values-b+{lang}+{region}" if region.isdigit() else f"values-{lang}-r{region}"
        lines = ['<?xml version="1.0" encoding="utf-8"?>', "<!-- Made by mobile/tools/strings.py: change mobile/strings or locales. -->", "<resources>"]
        if language == BASE:
            lines.append('    <string name="app_name" translatable="false">Spin</string>')
        for name in sorted(t):
            text = escape(placed(t[name], order[name], "s"))
            text = text.replace("\\", "\\\\").replace("'", "\\'").replace('"', '\\"').replace("\n", "\\n")
            if text[:1] in "@?":
                text = "\\" + text
            lines.append(f'    <string name="{name}">{text}</string>')
        lines.append("</resources>")
        if ANDROID / folder / "strings.xml" in out:
            sys.exit(f"{language}: another language is in {folder} already")
        out[ANDROID / folder / "strings.xml"] = "\n".join(lines) + "\n"
    names = "\n".join(f'    <locale android:name="{short(language) if language != BASE else "en"}" />' for language in texts)
    out[ANDROID / "xml/locales_config.xml"] = (
        '<?xml version="1.0" encoding="utf-8"?>\n<!-- Made by mobile/tools/strings.py. -->\n'
        f'<locale-config xmlns:android="http://schemas.android.com/apk/res/android">\n{names}\n</locale-config>\n'
    )
    return out


def main():
    texts, order = languages()
    files = {**ios(texts, order), **android(texts, order)}
    stale = [p for p, body in files.items() if not p.exists() or p.read_text(encoding="utf-8") != body]
    if "--check" in sys.argv[1:]:
        if stale:
            sys.exit("Out of date, run mobile/tools/strings.py:\n" + "\n".join(str(p.relative_to(ROOT)) for p in stale))
        return
    for path in stale:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(files[path], encoding="utf-8")
    print(f"{len(order)} texts, {len(texts)} languages, {len(stale)} files written")
    for language, t in texts.items():
        print(f"  {language}: {len(t)}")


main()
