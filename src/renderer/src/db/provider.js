/**
 * Datenbank-Fassade für das Frontend.
 *
 * In der Desktop-App laufen alle Zugriffe über typisierte Tauri-Kommandos
 * (Rust + SQLite). Im Browser-Entwicklungsmodus übernimmt MemoryDB.
 * Beide Implementierungen haben dieselbe API.
 */

import { invoke, isDesktop } from '../services/api.js'

const tauriDB = {
  async getProfile() {
    return invoke('db_get_profile')
  },
  async saveProfile(profile) {
    return invoke('db_save_profile', { profile })
  },
  async getServer() {
    return invoke('db_get_server')
  },
  async saveServer(server) {
    return invoke('db_save_server', { server })
  },
  async listChannels() {
    return invoke('db_list_channels', { includeUnsubscribed: false })
  },
  async listAllChannels() {
    return invoke('db_list_channels', { includeUnsubscribed: true })
  },
  async subscribeChannel(name, displayName = null, description = null, transport = 'nntp', visibility = 'public') {
    return invoke('db_subscribe_channel', { name, displayName, description, transport, visibility })
  },
  async unsubscribeChannel(id) {
    return invoke('db_unsubscribe_channel', { id })
  },
  async listPosts(channelId) {
    return invoke('db_list_posts', { channelId })
  },
  async openDm(counterpart, displayName = null) {
    return invoke('nostr_open_dm', { counterpart, displayName })
  },
  async sendDm(counterpart, body) {
    return invoke('nostr_send_dm', { counterpart, body })
  },
  async getAnnounceKey() {
    return invoke('db_get_announce')
  },
  async setAnnounceKey(value) {
    return invoke('db_set_announce', { value })
  },
  async listRelays() {
    return invoke('db_list_relays')
  },
  async addRelay(url) {
    return invoke('db_add_relay', { url })
  },
  async removeRelay(id) {
    return invoke('db_remove_relay', { id })
  },
  async setRelayEnabled(id, canRead, canWrite) {
    return invoke('db_set_relay_enabled', { id, canRead, canWrite })
  },
  async listBlocked() {
    return invoke('db_list_blocked')
  },
  async blockGroup(pattern) {
    return invoke('db_block_group', { pattern })
  },
  async unblockGroup(pattern) {
    return invoke('db_unblock_group', { pattern })
  },
}

let instance = null

export async function getDB() {
  if (instance) return instance
  if (isDesktop) {
    instance = tauriDB
  } else {
    const { MemoryDB } = await import('./memory-db.js')
    console.info('🔧 Kein Tauri-Kontext: Datenbank läuft im Arbeitsspeicher')
    instance = new MemoryDB()
  }
  return instance
}

export { isDesktop }
