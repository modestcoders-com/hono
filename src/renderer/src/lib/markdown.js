/**
 * Kleiner Markdown-Renderer für Beiträge.
 *
 * Bewusst ohne Abhängigkeit und bewusst eng: alles wird zuerst HTML-escaped und
 * danach nur mit eigenen Tags angereichert. Damit ist die Ausgabe auch dann
 * sicher, wenn sie über v-html eingefügt wird.
 *
 * Unterstützt: Überschriften, Absätze, Zeilenumbrüche, Fettschrift, Kursiv,
 * Durchgestrichen, Inline-Code, Codeblöcke, Zitate, Listen, Trennlinien, Links,
 * Bilder (data:-URL oder HTTPS).
 */

const ESCAPES = {
  '&': '&amp;',
  '<': '&lt;',
  '>': '&gt;',
  '"': '&quot;',
  "'": '&#39;',
}

export function escapeHtml(text) {
  return String(text).replace(/[&<>"']/g, char => ESCAPES[char])
}

const SAFE_SCHEME = /^(https?:\/\/|mailto:)/i
const SAFE_IMAGE = /^(data:image\/(?:jpeg|jpg|png|webp|gif);base64,[A-Za-z0-9+/=]+|https?:\/\/[^\s"'<>]+)$/i
const PLACEHOLDER = '\u0000'

/**
 * Innerhalb eines Absatzes: Code, Bilder, Links, Fett, Kursiv, Durchgestrichen.
 * `text` ist zu diesem Zeitpunkt bereits escaped.
 */
function inline(text) {
  const protectedParts = []
  const protect = html => {
    protectedParts.push(html)
    return `${PLACEHOLDER}${protectedParts.length - 1}${PLACEHOLDER}`
  }

  let out = text
    // Inline-Code zuerst, damit Sternchen darin nicht als Formatierung gelten.
    .replace(/`([^`\n]+)`/g, (_, code) => protect(`<code>${code}</code>`))
    // Bilder: eingebettetes data:-Bild oder HTTPS. Andere Quellen bleiben Text.
    .replace(/!\[([^\]\n]*)\]\(([^()\s]+)\)/g, (match, alt, url) => {
      if (!SAFE_IMAGE.test(url)) return match
      return protect(
        `<img class="md-image" src="${url}" alt="${alt || 'Bild'}" loading="lazy">`,
      )
    })
    // Markdown-Links; nur harmlose Schemata, kein javascript:
    .replace(/\[([^\]\n]+)\]\(([^()\s]+)\)/g, (match, label, url) => {
      if (!SAFE_SCHEME.test(url)) return match
      return protect(
        `<a href="${url}" target="_blank" rel="noopener noreferrer">${label}</a>`,
      )
    })
    // Fett vor Kursiv, sonst frisst ** den ersten Stern.
    .replace(/\*\*([^*\n]+)\*\*/g, '<strong>$1</strong>')
    .replace(/__([^_\n]+)__/g, '<strong>$1</strong>')
    .replace(/(^|[^*])\*([^*\n]+)\*/g, '$1<em>$2</em>')
    .replace(/(^|[^_])_([^_\n]+)_/g, '$1<em>$2</em>')
    .replace(/~~([^~\n]+)~~/g, '<del>$1</del>')

  // Platzhalter zurückholen, bis keine mehr übrig sind (verschachtelt möglich).
  while (out.includes(PLACEHOLDER)) {
    out = out.replace(
      new RegExp(`${PLACEHOLDER}(\\d+)${PLACEHOLDER}`, 'g'),
      (_, index) => protectedParts[Number(index)],
    )
  }
  return out
}

function paragraph(lines) {
  return `<p>${lines.map(line => inline(escapeHtml(line))).join('<br>')}</p>`
}

export function renderMarkdown(source) {
  if (!source) return ''

  const lines = String(source).replace(/\r\n?/g, '\n').split('\n')
  const blocks = []
  let paragraphLines = []

  const flushParagraph = () => {
    if (paragraphLines.length) {
      blocks.push(paragraph(paragraphLines))
      paragraphLines = []
    }
  }

  for (let index = 0; index < lines.length; index += 1) {
    const line = lines[index]

    // Codeblock
    if (/^\s*```/.test(line)) {
      flushParagraph()
      const code = []
      index += 1
      while (index < lines.length && !/^\s*```/.test(lines[index])) {
        code.push(lines[index])
        index += 1
      }
      blocks.push(`<pre><code>${escapeHtml(code.join('\n'))}</code></pre>`)
      continue
    }

    if (!line.trim()) {
      flushParagraph()
      continue
    }

    if (/^\s*([-*_])\s*\1\s*\1[\s\1]*$/.test(line)) {
      flushParagraph()
      blocks.push('<hr>')
      continue
    }

    const heading = line.match(/^(#{1,6})\s+(.*)$/)
    if (heading) {
      flushParagraph()
      const level = heading[1].length
      blocks.push(`<h${level}>${inline(escapeHtml(heading[2].trim()))}</h${level}>`)
      continue
    }

    if (/^\s*>\s?/.test(line)) {
      flushParagraph()
      const quoted = []
      while (index < lines.length && /^\s*>\s?/.test(lines[index])) {
        quoted.push(lines[index].replace(/^\s*>\s?/, ''))
        index += 1
      }
      index -= 1
      blocks.push(`<blockquote>${quoted.map(entry => inline(escapeHtml(entry))).join('<br>')}</blockquote>`)
      continue
    }

    if (/^\s*[-*+]\s+/.test(line)) {
      flushParagraph()
      const items = []
      while (index < lines.length && /^\s*[-*+]\s+/.test(lines[index])) {
        items.push(lines[index].replace(/^\s*[-*+]\s+/, ''))
        index += 1
      }
      index -= 1
      blocks.push(
        `<ul>${items.map(item => `<li>${inline(escapeHtml(item))}</li>`).join('')}</ul>`,
      )
      continue
    }

    if (/^\s*\d+[.)]\s+/.test(line)) {
      flushParagraph()
      const items = []
      while (index < lines.length && /^\s*\d+[.)]\s+/.test(lines[index])) {
        items.push(lines[index].replace(/^\s*\d+[.)]\s+/, ''))
        index += 1
      }
      index -= 1
      blocks.push(
        `<ol>${items.map(item => `<li>${inline(escapeHtml(item))}</li>`).join('')}</ol>`,
      )
      continue
    }

    paragraphLines.push(line)
  }

  flushParagraph()
  return blocks.join('\n')
}
