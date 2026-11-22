/**
 * Übersetzungen.
 *
 * Bewusst ohne Bibliothek: sechs Sprachen, flache Schlüssel mit Punktnotation,
 * Platzhalter in geschweiften Klammern. Pluralformen kommen von
 * `Intl.PluralRules`, weil Russisch drei Formen hat und Chinesisch nur eine.
 *
 * Die Quellsprache ist Deutsch (`de.json`). Fehlt ein Schlüssel in einer anderen
 * Sprache, wird der deutsche Text gezeigt – nie der rohe Schlüssel.
 */

import { ref } from 'vue'
import de from './locales/de.json'
import en from './locales/en.json'
import es from './locales/es.json'
import fr from './locales/fr.json'
import ru from './locales/ru.json'
import zh from './locales/zh.json'

export const LOCALES = [
  { code: 'de', label: 'Deutsch' },
  { code: 'en', label: 'English' },
  { code: 'fr', label: 'Français' },
  { code: 'ru', label: 'Русский' },
  { code: 'es', label: 'Español' },
  { code: 'zh', label: '中文（简体）' },
]

const MESSAGES = { de, en, fr, ru, es, zh }
const FALLBACK = 'de'
const STORAGE_KEY = 'hono.locale'

const LOCALE_CODES = LOCALES.map(locale => locale.code)

/** Die Systemsprache eingrenzen: `de-AT` → `de`, `zh-CN` → `zh`. */
function fromSystem() {
  const candidates = typeof navigator !== 'undefined' ? navigator.languages || [] : []
  for (const raw of candidates) {
    const base = String(raw).toLowerCase().split('-')[0]
    if (LOCALE_CODES.includes(base)) return base
  }
  return FALLBACK
}

function stored() {
  const value = localStorage.getItem(STORAGE_KEY)
  return LOCALE_CODES.includes(value) ? value : null
}

export const locale = ref(FALLBACK)

export function initLocale() {
  locale.value = stored() || fromSystem()
  document.documentElement.lang = locale.value
  return locale.value
}

export function setLocale(code) {
  if (!LOCALE_CODES.includes(code)) return locale.value
  locale.value = code
  localStorage.setItem(STORAGE_KEY, code)
  document.documentElement.lang = code
  return code
}

function lookup(code, key) {
  const table = MESSAGES[code] || {}
  const value = table[key]
  return typeof value === 'string' ? value : null
}

function interpolate(text, params) {
  if (!params) return text
  return text.replace(/\{(\w+)\}/g, (match, name) =>
    Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match,
  )
}

/** Übersetzter Text. Fehlt der Schlüssel, gilt Deutsch. */
export function t(key, params) {
  const text = lookup(locale.value, key) ?? lookup(FALLBACK, key) ?? key
  return interpolate(text, params)
}

/**
 * Zähltext. `key` verweist auf ein Objekt mit den Pluralformen
 * (`one`, `few`, `many`, `other`) oder direkt auf einen Text.
 */
export function tn(key, count, params) {
  const table = MESSAGES[locale.value] || {}
  const fallback = MESSAGES[FALLBACK]
  const entry = table[key] ?? fallback[key]

  if (typeof entry === 'string') {
    return interpolate(entry, { ...params, count })
  }
  if (!entry || typeof entry !== 'object') {
    return key
  }

  const rules = new Intl.PluralRules(locale.value)
  const category = rules.select(count)
  const text = entry[category] ?? entry.other ?? entry.one ?? key
  return interpolate(text, { ...params, count })
}

/** Datum und Uhrzeit in der gewählten Sprache. */
export function formatDate(value, options) {
  if (!value) return ''
  const parsed = value instanceof Date ? value : new Date(value)
  if (Number.isNaN(parsed.getTime())) return String(value)
  return parsed.toLocaleString(locale.value, options)
}

function timeOptions(extra) {
  return { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit', ...extra }
}

/** Kurzform wie „21.11., 11:46“ – für Beiträge und Listen. */
export function formatShort(value) {
  return formatDate(value, timeOptions())
}

