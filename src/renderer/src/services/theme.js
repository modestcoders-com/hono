/**
 * Theme-Verwaltung.
 *
 * Die Palette stammt aus dem alten nuez-Client (antikweiß auf #1a1515 / #1f1e1e / #2a2828).
 * Beim ersten Start entscheidet die Systemeinstellung, danach gilt die eigene Wahl.
 */

const THEME_KEY = 'hono.theme'

export const THEMES = ['dark', 'light']

export function storedTheme() {
  const value = localStorage.getItem(THEME_KEY)
  return THEMES.includes(value) ? value : null
}

export function preferredTheme() {
  const stored = storedTheme()
  if (stored) return stored
  const systemDark =
    typeof window !== 'undefined' &&
    window.matchMedia?.('(prefers-color-scheme: dark)').matches
  return systemDark ? 'dark' : 'light'
}

export function applyTheme(theme) {
  const next = THEMES.includes(theme) ? theme : 'light'
  document.documentElement.dataset.theme = next
  document.documentElement.style.colorScheme = next
  return next
}

export function setTheme(theme) {
  const next = applyTheme(theme)
  if (storedTheme()) {
    localStorage.setItem(THEME_KEY, next)
  }
  return next
}

export function rememberTheme(theme) {
  const next = applyTheme(theme)
  localStorage.setItem(THEME_KEY, next)
  return next
}

export function initTheme() {
  return applyTheme(preferredTheme())
}
