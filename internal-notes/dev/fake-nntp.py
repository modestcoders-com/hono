#!/usr/bin/env python3
"""Kleiner NNTP-Server für die Entwicklung, ohne TLS.

Beantwortet genau die Kommandos, die hono benutzt, und schreibt
gepostete Artikel nach /tmp/hono-posted.txt.

Start:  python3 internal-notes/dev/fake-nntp.py [port]
"""

import socket
import sys
import threading

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 1119
GROUP = "alt.hono.test"
POST_LOG = "/tmp/hono-posted.txt"

OVERVIEW = [
    "11\tWillkommen\tAlice <alice@example.org>\t"
    "Fri, 14 Nov 2026 10:00:00 +0000\t<a11@example.org>\t\t120\t4",
    "12\tRe: Willkommen\tBob <bob@example.org>\t"
    "Fri, 14 Nov 2026 11:00:00 +0000\t<a12@example.org>\t<a11@example.org>\t140\t5",
]

ARTICLES = {
    "A11": (
        "220 11 <a11@example.org>\r\n"
        "From: Alice <alice@example.org>\r\n"
        "Subject: Willkommen\r\n"
        "Date: Fri, 14 Nov 2026 10:00:00 +0000\r\n"
        "Message-ID: <a11@example.org>\r\n"
        "\r\n"
        "..fuehrender Punkt\r\n"
        "Erster Beitrag\r\n"
        ".\r\n"
    ),
    "A12": (
        "220 12 <a12@example.org>\r\n"
        "From: Bob <bob@example.org>\r\n"
        "Subject: Re: Willkommen\r\n"
        "Date: Fri, 14 Nov 2026 11:00:00 +0000\r\n"
        "Message-ID: <a12@example.org>\r\n"
        "References: <a11@example.org>\r\n"
        "In-Reply-To: <a11@example.org>\r\n"
        "\r\n"
        "Antwort darauf\r\n"
        ".\r\n"
    ),
}


def overview_for(range_text):
    try:
        low, high = (int(part) for part in range_text.split("-"))
    except ValueError:
        low, high = 11, 12
    lines = [line for line in OVERVIEW if low <= int(line.split("\t")[0]) <= high]
    return "224 overview follows\r\n" + "".join(line + "\r\n" for line in lines) + ".\r\n"


def handle(conn):
    fp = conn.makefile("rwb")
    fp.write(b"200 fake ready\r\n")
    fp.flush()
    try:
        while True:
            raw = fp.readline()
            if not raw:
                break
            line = raw.decode("utf-8", "replace").rstrip("\r\n")
            upper = line.upper()
            print("<<", line, flush=True)

            if upper.startswith("CAPABILITIES"):
                fp.write(b"101 Capability list\r\nVERSION 2\r\nREADER\r\nPOST\r\nOVER\r\n.\r\n")
            elif upper.startswith("AUTHINFO USER"):
                fp.write(b"381 Password required\r\n")
            elif upper.startswith("AUTHINFO PASS"):
                fp.write(b"281 Authentication accepted\r\n")
            elif upper.startswith("LIST ACTIVE"):
                fp.write(
                    b"215 list follows\r\n"
                    b"alt.hono.test 12 11 y\r\n"
                    b"alt.leer 0 0 n\r\n.\r\n"
                )
            elif upper.startswith("GROUP "):
                fp.write(b"211 2 11 12 alt.hono.test\r\n")
            elif upper.startswith("OVER"):
                fp.write(overview_for(line[4:].strip()).encode())
            elif upper.startswith("ARTICLE "):
                key = "A12" if "A12" in upper else "A11"
                fp.write(ARTICLES[key].encode())
            elif upper == "POST":
                fp.write(b"340 send article\r\n")
                fp.flush()
                article = []
                while True:
                    data = fp.readline()
                    if not data:
                        break
                    text = data.decode("utf-8", "replace")
                    if text.rstrip("\r\n") == ".":
                        break
                    article.append(text)
                with open(POST_LOG, "a", encoding="utf-8") as log:
                    log.write("".join(article) + "\n---\n")
                fp.write(b"240 article received\r\n")
            elif upper == "QUIT":
                fp.write(b"205 bye\r\n")
                fp.flush()
                break
            else:
                fp.write(b"500 unknown\r\n")
            fp.flush()
    finally:
        conn.close()


def main():
    server = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    server.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    server.bind(("127.0.0.1", PORT))
    server.listen(8)
    print(f"fake NNTP on 127.0.0.1:{PORT}", flush=True)
    while True:
        conn, _ = server.accept()
        threading.Thread(target=handle, args=(conn,), daemon=True).start()


if __name__ == "__main__":
    main()
