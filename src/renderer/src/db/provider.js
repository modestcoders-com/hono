/**
 * DB-Provider für nooze
 * 
 * Nutzt SQLite (Tauri-Desktop-Kontext) via @tauri-apps/plugin-sql.
 * Fallback: In-Memory-Objekt für den Browser-Dev-Modus.
 */

let dbInstance = null

export async function getDB() {
  if (dbInstance) return dbInstance

  // Prüfen, ob Tauri-Kontext (withGlobalTauri: true setzt window.__TAURI__)
  const isTauri = typeof window !== 'undefined' &&
    window.__TAURI__ &&
    window.__TAURI__.core &&
    typeof window.__TAURI__.core.invoke === 'function'

  if (isTauri) {
    const { TauriDB } = await import('./tauri-db.js')
    dbInstance = new TauriDB()
    console.log('🔵 DB-Provider: Tauri-Kontext erkannt')
  } else {
    // Browser-Dev-Modus → In-Memory-Fallback
    console.log('🟡 DB-Provider: Browser-Dev-Modus (kein Tauri-IPC)')
    const { MemoryDB } = await import('./memory-db.js')
    dbInstance = new MemoryDB()
  }

  await dbInstance.init()
  return dbInstance
}

export default { getDB }
