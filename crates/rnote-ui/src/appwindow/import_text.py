"""Read editable text without running document code or resolving external resources."""
from html.parser import HTMLParser
from pathlib import Path
from zipfile import BadZipFile, ZipFile
import re
import sys
import xml.etree.ElementTree as ET


MAX_TEXT_BYTES = 64 * 1024 * 1024
BLOCKS = {"br", "p", "div", "li", "tr", "pre", "blockquote", *(f"h{i}" for i in range(1, 7))}
HIDDEN = {"script", "style", "head", "template"}
WORD = "{http://schemas.openxmlformats.org/wordprocessingml/2006/main}"
ODT = "{urn:oasis:names:tc:opendocument:xmlns:text:1.0}"


class PageText(HTMLParser):
    def __init__(self):
        super().__init__()
        self.parts = []
        self.hidden = []

    def handle_starttag(self, tag, attrs):
        if tag in HIDDEN:
            self.hidden.append(tag)
        elif not self.hidden and tag in BLOCKS:
            self.parts.append("\n")
        elif not self.hidden and tag in {"td", "th"}:
            self.parts.append("  ")

    def handle_endtag(self, tag):
        if self.hidden:
            if tag == self.hidden[-1]:
                self.hidden.pop()
        elif tag in BLOCKS:
            self.parts.append("\n")

    def handle_data(self, text):
        if not self.hidden:
            self.parts.append(text)


def word_paragraph(paragraph):
    pieces = {WORD + "tab": "\t", WORD + "br": "\n", WORD + "cr": "\n"}
    return "".join((part.text or "") if part.tag == WORD + "t" else pieces.get(part.tag, "")
                   for part in paragraph.iter())


def odt_paragraph(node):
    parts = [node.text or ""]
    for child in node:
        if child.tag == ODT + "s":
            count = int(child.get(ODT + "c", 1))
            parts.append(" " * min(max(count, 0), 10_000))
        elif child.tag == ODT + "tab":
            parts.append("\t")
        elif child.tag == ODT + "line-break":
            parts.append("\n")
        else:
            parts.append(odt_paragraph(child))
        parts.append(child.tail or "")
    return "".join(parts)


def extract(path):
    ext = path.suffix.lower()
    if ext in (".htm", ".html"):
        with path.open("rb") as source:
            data = source.read(MAX_TEXT_BYTES + 1)
        if len(data) > MAX_TEXT_BYTES:
            raise ValueError("Document text exceeds the 64 MiB import limit")
        parser = PageText()
        if data.startswith((b"\xff\xfe", b"\xfe\xff")):
            decoded = data.decode("utf-16")
        else:
            charset = re.search(rb"""<meta[^>]*charset\s*=\s*["']?([\w-]+)""",
                                data[:4096], re.IGNORECASE)
            decoded = data.decode(charset[1].decode("ascii") if charset else "utf-8-sig")
        parser.feed(decoded)
        parser.close()
        return "\n".join(line.strip() for line in "".join(parser.parts).splitlines() if line.strip())

    with ZipFile(path) as archive:
        member = archive.getinfo("word/document.xml" if ext == ".docx" else "content.xml")
        if member.file_size > MAX_TEXT_BYTES:
            raise ValueError("Document text exceeds the 64 MiB import limit")
        root = ET.fromstring(archive.read(member))
    if ext == ".docx":
        return "\n".join(word_paragraph(paragraph) for paragraph in root.iter(WORD + "p"))
    return "\n".join(odt_paragraph(paragraph) for paragraph in root.iter()
                     if paragraph.tag in {ODT + "p", ODT + "h"})


if __name__ == "__main__":
    try:
        text = extract(Path(sys.argv[1]))
        if not text.strip():
            raise ValueError("No editable text found")
        sys.stdout.buffer.write(text.encode("utf-8"))
    except (BadZipFile, OSError, ValueError, LookupError, ET.ParseError) as error:
        sys.exit(str(error))
