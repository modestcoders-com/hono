/**
 * MemoryDB: Ersatz für die SQLite-Schicht im Browser-Entwicklungsmodus.
 * Gleiche API wie die Tauri-Kommandos, Daten liegen nur im Arbeitsspeicher.
 */

export class MemoryDB {
  constructor() {
    this.profile = { alias: '', mail: '', avatar: '' }
    this.server = null
    this.channels = []
    this.posts = new Map()
    this.relays = []
    this.blocked = []
    this.nextChannelId = 1
    this.nextPostId = 1
    this.nextRelayId = 1
  }

  async getProfile() {
    return { ...this.profile }
  }

  async saveProfile(profile) {
    this.profile = { ...this.profile, ...profile }
  }

  async getServer() {
    return this.server
      ? { ...this.server, has_password: !!this.server.password }
      : null
  }

  async saveServer(server) {
    const existing = this.server || {}
    this.server = {
      ...server,
      password: server.password || existing.password || null,
    }
  }

  async listChannels() {
    return this.channels.filter(c => c.subscribed)
  }

  async listAllChannels() {
    return this.channels.map(c => ({ ...c }))
  }

  async subscribeChannel(name, displayName = null, description = null, transport = 'nntp', visibility = 'public') {
    const existing = this.channels.find(c => c.name === name)
    if (existing) {
      existing.subscribed = true
      if (displayName) existing.display_name = displayName
      if (description) existing.description = description
      return { ...existing }
    }
    const channel = {
      id: this.nextChannelId++,
      name,
      display_name: displayName || name,
      description: description || '',
      subscribed: true,
      last_article: 0,
      transport,
      scope: 'group',
      visibility,
    }
    this.channels.push(channel)
    return { ...channel }
  }

  async unsubscribeChannel(id) {
    const channel = this.channels.find(c => c.id === id)
    if (channel) channel.subscribed = false
  }

  async listPosts(channelId) {
    return [...(this.posts.get(channelId) || [])]
  }

  async listRelays() {
    return this.relays.map(relay => ({ ...relay }))
  }

  async addRelay(url) {
    const normalized = url.includes('://') ? url : `wss://${url}`
    const existing = this.relays.find(relay => relay.url === normalized)
    if (existing) return { ...existing }
    const relay = { id: this.nextRelayId++, url: normalized, can_read: true, can_write: true }
    this.relays.push(relay)
    return { ...relay }
  }

  async removeRelay(id) {
    this.relays = this.relays.filter(relay => relay.id !== id)
  }

  async setRelayEnabled(id, canRead, canWrite) {
    const relay = this.relays.find(entry => entry.id === id)
    if (relay) {
      relay.can_read = canRead
      relay.can_write = canWrite
    }
  }

  async listBlocked() {
    return [...this.blocked]
  }

  async blockGroup(pattern) {
    const value = pattern.trim()
    if (value && !this.blocked.includes(value)) this.blocked.push(value)
  }

  async unblockGroup(pattern) {
    this.blocked = this.blocked.filter(entry => entry !== pattern)
  }

}

export default MemoryDB
