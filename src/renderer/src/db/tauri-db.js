/**
 * Tauri-DB: SQLite via Rust-seitige Tauri-Kommandos (rusqlite)
 * 
 * Nutzt window.__TAURI__.core.invoke() für db_init, db_query, db_execute.
 * Kein @tauri-apps/plugin-sql mehr nötig.
 */

export class TauriDB {
  constructor() {
    this.ready = false
    this.channelDBs = {}
  }

  async _invoke(cmd, args = {}) {
    return window.__TAURI__.core.invoke(cmd, args)
  }

  async init() {
    try {
      const result = await this._invoke('db_init')
      console.log(`✅ DB initialized (${result})`)
      this.ready = true
    } catch (err) {
      console.error('❌ Tauri-DB init failed:', err)
    }
  }

  async _query(sql, params = []) {
    const raw = await this._invoke('db_query', { sql, params })
    return JSON.parse(raw) // Rust returned JSON-String
  }

  async _execute(sql, params = []) {
    return await this._invoke('db_execute', { sql, params })
  }

  // === User ===
  async getUser() {
    if (!this.ready) return null
    const rows = await this._query('SELECT * FROM User LIMIT 1')
    return rows.length ? this._rowsToObjects(rows, ['id','avatar','account','mail','hostId','passHash','createdAt','updatedAt'])[0] : null
  }

  async saveUser(data) {
    if (!this.ready) return
    const existing = await this.getUser()
    if (existing) {
      await this._execute(
        `UPDATE User SET avatar=?, account=?, mail=?, hostId=?, passHash=?, updatedAt=datetime('now') WHERE id=?`,
        [data.avatar || '', data.account || '', data.mail, data.hostId || '', data.passHash || '', existing.id]
      )
    } else {
      await this._execute(
        `INSERT INTO User (avatar, account, mail, hostId, passHash) VALUES (?, ?, ?, ?, ?)`,
        [data.avatar || '', data.account || '', data.mail, data.hostId || '', data.passHash || '']
      )
    }
  }

  // === Channels ===
  async getChannels() {
    if (!this.ready) return []
    const rows = await this._query('SELECT * FROM Channels ORDER BY name ASC')
    return this._rowsToObjects(rows, ['id','name','displayName','passphraseHash','visibility','publicKey','privateKey','createdAt'])
  }

  async addChannel(name, displayName, visibility = 'private', publicKey = null, privateKey = null) {
    if (!this.ready) return
    await this._execute(
      `INSERT OR IGNORE INTO Channels (name, displayName, visibility, publicKey, privateKey) VALUES (?, ?, ?, ?, ?)`,
      [name, displayName || name, visibility, publicKey || '', privateKey || '']
    )
  }

  // === Contacts ===
  async getContacts() {
    if (!this.ready) return []
    const rows = await this._query('SELECT * FROM Contacts ORDER BY name ASC')
    return this._rowsToObjects(rows, ['id','hostId','name','avatar','groupKey','isBlocked','createdAt','updatedAt'])
  }

  async getContact(hostId) {
    if (!this.ready) return null
    const rows = await this._query('SELECT * FROM Contacts WHERE hostId = ?', [hostId])
    return rows.length ? this._rowsToObjects(rows, ['id','hostId','name','avatar','groupKey','isBlocked','createdAt','updatedAt'])[0] : null
  }

  async saveContact(data) {
    if (!this.ready) return
    const existing = await this.getContact(data.hostId)
    if (existing) {
      await this._execute(
        `UPDATE Contacts SET name=?, avatar=?, groupKey=?, isBlocked=?, updatedAt=datetime('now') WHERE hostId=?`,
        [data.name || '', data.avatar || '', data.groupKey || '', data.isBlocked || 0, data.hostId]
      )
    } else {
      await this._execute(
        `INSERT INTO Contacts (hostId, name, avatar, groupKey, isBlocked) VALUES (?, ?, ?, ?, ?)`,
        [data.hostId, data.name || '', data.avatar || '', data.groupKey || '', data.isBlocked || 0]
      )
    }
  }

  async blockContact(hostId, blocked = true) {
    if (!this.ready) return
    await this._execute(
      `UPDATE Contacts SET isBlocked=?, updatedAt=datetime('now') WHERE hostId=?`,
      [blocked ? 1 : 0, hostId]
    )
  }

  async deleteContact(hostId) {
    if (!this.ready) return
    await this._execute('DELETE FROM Contacts WHERE hostId = ?', [hostId])
  }

  // === Posts (per-channel DB) ===
  async _ensureChannelDB(channel) {
    if (this.channelDBs[channel]) return
    // Per-channel DBs werden über separate Dateien verwaltet
    // Fürs erste nutzen wir die core.db mit channel-Spalte
    await this._execute(`CREATE TABLE IF NOT EXISTS posts_${channel} (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      hasReply INTEGER DEFAULT 0,
      author TEXT,
      authorHostId TEXT,
      avatar TEXT,
      title TEXT,
      content TEXT,
      date TEXT,
      files TEXT,
      purl TEXT,
      pdf TEXT
    )`)
    await this._execute(`CREATE TABLE IF NOT EXISTS replies_${channel} (
      id INTEGER PRIMARY KEY AUTOINCREMENT,
      postId INTEGER NOT NULL,
      date TEXT,
      author TEXT,
      authorHostId TEXT,
      avatar TEXT,
      title TEXT,
      content TEXT,
      files TEXT,
      pdf TEXT,
      rurl TEXT
    )`)
    this.channelDBs[channel] = true
  }

  async getPosts(channel = 'general') {
    if (!this.ready) return []
    await this._ensureChannelDB(channel)
    const rows = await this._query(`SELECT * FROM posts_${channel} ORDER BY date DESC`)
    const posts = this._rowsToObjects(rows, ['id','hasReply','author','authorHostId','avatar','title','content','date','files','purl','pdf'])
    for (const post of posts) {
      post.replies = await this.getReplies(channel, post.id)
    }
    return posts
  }

  async addPost(channel, data) {
    if (!this.ready) return
    await this._ensureChannelDB(channel)
    await this._execute(
      `INSERT INTO posts_${channel} (author, authorHostId, avatar, title, content, date, files, purl, pdf) 
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      [data.author, data.authorHostId || '', data.avatar || '', data.title || '', data.content || '', data.date || '', data.files || '', data.url || '', data.pdf || '']
    )
  }

  async getReplies(channel, postId) {
    if (!this.ready) return []
    await this._ensureChannelDB(channel)
    const rows = await this._query(`SELECT * FROM replies_${channel} WHERE postId = ? ORDER BY date ASC`, [String(postId)])
    return this._rowsToObjects(rows, ['id','postId','date','author','authorHostId','avatar','title','content','files','pdf','rurl'])
  }

  async addReply(channel, data) {
    if (!this.ready) return
    await this._ensureChannelDB(channel)
    await this._execute(
      `INSERT INTO replies_${channel} (postId, date, author, authorHostId, avatar, title, content, files, pdf, rurl) 
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`,
      [String(data.postId), data.date || '', data.author || '', data.authorHostId || '', data.avatar || '', data.title || '', data.content || '', data.files || '', data.pdf || '', data.url || '']
    )
    await this._execute(`UPDATE posts_${channel} SET hasReply = 1 WHERE id = ?`, [String(data.postId)])
  }

  // === Settings ===
  async getSettings() {
    if (!this.ready) return null
    const rows = await this._query('SELECT * FROM Settings LIMIT 1')
    return rows.length ? this._rowsToObjects(rows, ['id','tracker1','tracker2','theme','updatedAt'])[0] : null
  }

  async saveSettings(data) {
    if (!this.ready) return
    const existing = await this.getSettings()
    if (existing) {
      await this._execute(
        `UPDATE Settings SET tracker1=?, tracker2=?, theme=?, updatedAt=datetime('now') WHERE id=?`,
        [data.tracker1 || '', data.tracker2 || '', data.theme || 'dark', existing.id]
      )
    } else {
      await this._execute(
        `INSERT INTO Settings (tracker1, tracker2, theme) VALUES (?, ?, ?)`,
        [data.tracker1 || '', data.tracker2 || '', data.theme || 'dark']
      )
    }
  }

  // === Hilfsfunktion: Array von Arrays in Objekte umwandeln ===
  _rowsToObjects(rows, keys) {
    return rows.map(row => {
      const obj = {}
      keys.forEach((key, i) => {
        obj[key] = row[i] !== undefined && row[i] !== null ? row[i] : null
      })
      return obj
    })
  }
}

export default TauriDB