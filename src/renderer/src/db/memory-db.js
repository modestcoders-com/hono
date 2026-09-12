/**
 * MemoryDB: In-Memory-Fallback für den Browser-Dev-Modus
 * 
 * Gleiche API wie TauriDB, aber alles im RAM.
 * Daten gehen beim Neuladen verloren - nur zum Testen!
 */

export class MemoryDB {
  constructor() {
    this.data = {
      user: null,
      settings: null,
      channels: [{ id: 1, name: 'general', displayName: 'General' }],
      contacts: [],
      posts: {},
      replies: {}
    }
  }

  async init() {
    console.log('📝 Memory-DB initialisiert (Browser-Dev-Modus)')
    return true
  }

  // === User ===
  async getUser() {
    return this.data.user
  }

  async saveUser(data) {
    this.data.user = { ...this.data.user, ...data, id: 1 }
  }

  // === Channels ===
  async getChannels() {
    return this.data.channels
  }

  async addChannel(name, displayName) {
    if (!this.data.channels.find(c => c.name === name)) {
      this.data.channels.push({ id: this.data.channels.length + 1, name, displayName: displayName || name })
    }
  }

  // === Contacts ===
  async getContacts() {
    return this.data.contacts
  }

  async getContact(hostId) {
    return this.data.contacts.find(c => c.hostId === hostId) || null
  }

  async saveContact(data) {
    const existing = this.data.contacts.findIndex(c => c.hostId === data.hostId)
    if (existing >= 0) {
      this.data.contacts[existing] = { ...this.data.contacts[existing], ...data }
    } else {
      this.data.contacts.push({ ...data, id: this.data.contacts.length + 1 })
    }
  }

  async blockContact(hostId, blocked = true) {
    const contact = this.data.contacts.find(c => c.hostId === hostId)
    if (contact) contact.isBlocked = blocked ? 1 : 0
  }

  async deleteContact(hostId) {
    this.data.contacts = this.data.contacts.filter(c => c.hostId !== hostId)
  }

  // === Posts ===
  async getPosts(channel = 'general') {
    return (this.data.posts[channel] || []).sort((a, b) => new Date(b.date) - new Date(a.date))
  }

  async addPost(channel, data) {
    if (!this.data.posts[channel]) this.data.posts[channel] = []
    const post = { ...data, id: this.data.posts[channel].length + 1, replies: [] }
    this.data.posts[channel].push(post)
  }

  // === Replies ===
  async getReplies(channel, postId) {
    return (this.data.replies[channel] || []).filter(r => r.postId === postId)
  }

  async addReply(channel, data) {
    if (!this.data.replies[channel]) this.data.replies[channel] = []
    this.data.replies[channel].push(data)
  }

  // === Settings ===
  async getSettings() {
    return this.data.settings
  }

  async saveSettings(data) {
    this.data.settings = { ...this.data.settings, ...data, id: 1 }
  }
}

export default MemoryDB
