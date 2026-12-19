/**
 * Bildkomprimierung für Beiträge.
 *
 * Bilder werden auf höchstens 320 px Kantenlänge verkleinert und als JPEG mit
 * abnehmender Qualität kodiert, bis sie in etwa unter 15 KB bleiben. Das
 * Ergebnis ist ein data:-URL, der direkt im Beitragstext (Markdown) steckt —
 * klein genug für Relais-Events und NNTP-Artikel.
 */

export const IMAGE_MAX_SIDE = 320
export const IMAGE_MAX_BYTES = 15000

function readAsDataUrl(file) {
  return new Promise((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = event => resolve(String(event.target.result))
    reader.onerror = () => reject(new Error('Bild konnte nicht gelesen werden'))
    reader.readAsDataURL(file)
  })
}

function loadImage(src) {
  return new Promise((resolve, reject) => {
    const image = new Image()
    image.onload = () => resolve(image)
    image.onerror = () => reject(new Error('Bild konnte nicht geöffnet werden'))
    image.src = src
  })
}

export function dataUrlBytes(url) {
  const comma = String(url).indexOf(',')
  if (comma < 0) return 0
  const base64 = String(url).slice(comma + 1)
  let padding = 0
  if (base64.endsWith('==')) padding = 2
  else if (base64.endsWith('=')) padding = 1
  return Math.floor((base64.length * 3) / 4) - padding
}

/**
 * @param {File|Blob} file
 * @returns {Promise<{ dataUrl: string, bytes: number, width: number, height: number }>}
 */
export async function compressImage(file, options = {}) {
  const maxSide = options.maxSide || IMAGE_MAX_SIDE
  const maxBytes = options.maxBytes || IMAGE_MAX_BYTES

  if (!file || !String(file.type || '').startsWith('image/')) {
    throw new Error('Keine Bilddatei')
  }

  const source = await readAsDataUrl(file)
  const image = await loadImage(source)
  const naturalWidth = image.naturalWidth || image.width
  const naturalHeight = image.naturalHeight || image.height
  if (!naturalWidth || !naturalHeight) throw new Error('Bild ist leer')

  let width = naturalWidth
  let height = naturalHeight
  const scale = Math.min(1, maxSide / Math.max(width, height))
  width = Math.max(1, Math.round(width * scale))
  height = Math.max(1, Math.round(height * scale))

  const canvas = document.createElement('canvas')
  const context = canvas.getContext('2d')
  const qualities = [0.82, 0.74, 0.66, 0.58, 0.5, 0.42, 0.35, 0.3]

  let best = ''
  for (let attempt = 0; attempt < 4; attempt += 1) {
    canvas.width = width
    canvas.height = height
    // JPEG hat keine Transparenz: weißer Hintergrund statt Schwarz.
    context.fillStyle = '#ffffff'
    context.fillRect(0, 0, width, height)
    context.drawImage(image, 0, 0, width, height)

    for (const quality of qualities) {
      const dataUrl = canvas.toDataURL('image/jpeg', quality)
      best = dataUrl
      if (dataUrlBytes(dataUrl) <= maxBytes) {
        return { dataUrl, bytes: dataUrlBytes(dataUrl), width, height }
      }
    }

    // Immer noch zu groß: eine Stufe weiter verkleinern.
    width = Math.max(96, Math.round(width * 0.8))
    height = Math.max(96, Math.round(height * 0.8))
  }

  return { dataUrl: best, bytes: dataUrlBytes(best), width, height }
}

export function imageMarkdown(dataUrl, alt = 'Bild') {
  return `![${alt}](${dataUrl})`
}
