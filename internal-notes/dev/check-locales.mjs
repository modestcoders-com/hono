#!/usr/bin/env node
/**
 * Prüft Übersetzungsdateien gegen de.json.
 *
 *   node internal-notes/dev/check-locales.mjs
 *
 * Geprüft wird: gleiche Schlüssel, keine leeren Werte, gleiche Platzhalter,
 * Pluralformen für die Zielsprache vorhanden.
 */
import { readFileSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

const dir = 'src/renderer/src/i18n/locales'
const source = JSON.parse(readFileSync(join(dir, 'de.json'), 'utf8'))

const PLURAL = { de: ['one', 'other'], en: ['one', 'other'], es: ['one', 'other'], fr: ['one', 'many', 'other'], ru: ['one', 'few', 'many', 'other'], zh: ['other'] }
const placeholders = text => [...String(text).matchAll(/\{(\w+)\}/g)].map(m => m[1]).sort()

let problems = 0
const files = readdirSync(dir).filter(name => name.endsWith('.json') && name !== 'de.json')

for (const file of files) {
  const code = file.replace('.json', '')
  let table
  try {
    table = JSON.parse(readFileSync(join(dir, file), 'utf8'))
  } catch (error) {
    console.log(`${file}: KEIN GÜLTIGES JSON – ${error.message}`)
    problems++
    continue
  }

  const missing = Object.keys(source).filter(key => !(key in table))
  const extra = Object.keys(table).filter(key => !(key in source))
  const empty = Object.keys(table).filter(key => {
    const value = table[key]
    if (typeof value === 'string') return !value.trim()
    if (value && typeof value === 'object') return Object.values(value).some(v => !String(v).trim())
    return true
  })

  if (missing.length) { console.log(`${file}: ${missing.length} fehlende Schlüssel, z. B. ${missing.slice(0, 5).join(', ')}`); problems++ }
  if (extra.length) { console.log(`${file}: ${extra.length} zusätzliche Schlüssel: ${extra.slice(0, 5).join(', ')}`); problems++ }
  if (empty.length) { console.log(`${file}: leere Werte: ${empty.slice(0, 5).join(', ')}`); problems++ }

  for (const key of Object.keys(source)) {
    if (!(key in table)) continue
    const a = source[key]
    const b = table[key]

    if (typeof a === 'string' && typeof b === 'string') {
      const pa = placeholders(a).join(',')
      const pb = placeholders(b).join(',')
      if (pa !== pb) { console.log(`${file}: ${key} Platzhalter ${pb || '—'} statt ${pa || '—'}`); problems++ }
    } else if (a && typeof a === 'object' && b && typeof b === 'object') {
      for (const category of PLURAL[code] || ['other']) {
        if (!b[category]) { console.log(`${file}: ${key} Pluralform „${category}“ fehlt`); problems++ }
      }
      for (const category of Object.keys(b)) {
        if (!placeholders(b[category]).includes('count')) { console.log(`${file}: ${key}.${category} nutzt {count} nicht`); problems++ }
      }
    } else if (typeof a !== typeof b) {
      console.log(`${file}: ${key} hat falsche Form`)
      problems++
    }
  }
}

console.log(problems === 0 ? `Alle ${files.length} Übersetzungen vollständig.` : `${problems} Probleme.`)
process.exit(problems === 0 ? 0 : 1)
