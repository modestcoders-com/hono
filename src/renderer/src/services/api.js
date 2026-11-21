import { invoke as tauriInvoke } from '@tauri-apps/api/core'

export const isDesktop =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

export async function invoke(command, args = {}) {
  if (!isDesktop) {
    throw new Error('Diese Funktion ist nur in der Desktop-App verfügbar')
  }
  return tauriInvoke(command, args)
}

export function errorText(error) {
  if (error == null) return 'Unbekannter Fehler'
  if (typeof error === 'string') return error
  if (error instanceof Error) return error.message
  try {
    return JSON.stringify(error)
  } catch {
    return String(error)
  }
}
