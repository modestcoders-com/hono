import { computed, reactive } from 'vue'
import { getDB } from '../db/provider.js'
import { errorText, invoke, isDesktop } from '../services/api.js'
import { t, tn } from '../i18n/index.js'

const ACTIVE_KEY = 'hono.activeChannel'

/// Technische Kanäle, die nicht als Chat in der Seitenleiste stehen.
const INTERNAL_GROUPS = new Set(['hono-groups'])

export const session = reactive({
  ready: false,
  view: 'groups',
  profile: { alias: '', mail: '', avatar: '' },
  server: null,
  channels: [],
  activeChannelId: null,
  posts: [],
  settingsTab: 'nostr',
  transport: 'nostr',
  contacts: [],
  selectedContact: null,
  personalChannelId: null,
  personalPosts: [],
  news: [],
  newsSince: '',
  directory: [],
  announceKey: '',
  replyTo: null,
  connection: { connected: false, tls: false, canPost: false, greeting: '' },
  nostr: { hasIdentity: false, npub: '', public: '', relays: 0, subscribedGroups: 0 },
  relays: [],
  blocked: [],
  busy: false,
  status: '',
  error: '',
})

/// Nur Kanäle des aktiven Transports. Ein Kanal des anderen Transports darf
/// nie „aktiv“ sein, sonst bleibt nach dem Umschalten der alte Chat stehen.
export const activeChannel = computed(
  () =>
    session.channels.find(
      c => c.id === session.activeChannelId && c.transport === session.transport,
    ) || null,
)

/// Beiträge, die die aktuelle Ansicht zeigen darf. In `hono-announce` bleibt
/// bei gesetztem Hinweis-Schlüssel nur, wer wirklich Hinweise schreibt.
export const visiblePosts = computed(() => {
  const channel = activeChannel.value
  const key = session.announceKey.trim()
  if (channel?.name === 'hono-announce' && key) {
    return session.posts.filter(post => post.author_address === key)
  }
  return session.posts
})

export const threadedPosts = computed(() => {
  const byMessageId = new Map()
  for (const post of visiblePosts.value) {
    if (post.message_id) byMessageId.set(post.message_id, post)
  }

  const depthOf = post => {
    let depth = 0
    let parent = post.in_reply_to ? byMessageId.get(post.in_reply_to) : null
    while (parent && depth < 3) {
      depth += 1
      parent = parent.in_reply_to ? byMessageId.get(parent.in_reply_to) : null
    }
    return depth
  }

  return visiblePosts.value.map(post => ({
    post,
    depth: depthOf(post),
    parent: post.in_reply_to ? byMessageId.get(post.in_reply_to) : null,
  }))
})

let statusTimer = null

export function notify(message) {
  session.error = ''
  session.status = message
  clearTimeout(statusTimer)
  statusTimer = setTimeout(() => {
    session.status = ''
  }, 5000)
}

export function fail(message) {
  session.status = ''
  session.error = message
  clearTimeout(statusTimer)
  statusTimer = setTimeout(() => {
    session.error = ''
  }, 9000)
}

export async function openView(view) {
  session.view = view

  // PM-Ansicht: nur ein Direktnachricht-Kanal darf dort aktiv sein.
  if (view === 'dm') {
    const current = activeChannel.value
    if (current && current.scope === 'dm') return
    const next = session.channels.find(
      channel => channel.transport === session.transport && channel.scope === 'dm',
    )
    session.replyTo = null
    session.activeChannelId = next?.id ?? null
    if (next) localStorage.setItem(ACTIVE_KEY, String(next.id))
    await loadPosts()
    return
  }

  if (view !== 'groups') return

  // Die Gruppenansicht zeigt nur Gruppen. Kommt man aus einer
  // Direktnachricht, darf dort nicht weiter der alte DM-Chat stehenbleiben.
  const current = activeChannel.value
  if (current && current.scope === 'group') return

  const next = session.channels.find(
    channel =>
      channel.transport === session.transport &&
      channel.scope === 'group' &&
      !INTERNAL_GROUPS.has(channel.name),
  )
  session.replyTo = null
  session.activeChannelId = next?.id ?? null
  if (next) localStorage.setItem(ACTIVE_KEY, String(next.id))
  await loadPosts()
}

export async function init() {
  if (session.ready) return
  const db = await getDB()

  session.profile = await db.getProfile()
  session.server = await db.getServer()
  session.channels = await db.listChannels()

  const stored = Number(localStorage.getItem(ACTIVE_KEY))
  const usable = session.channels.filter(
    c => c.scope === 'group' && !INTERNAL_GROUPS.has(c.name),
  )
  const exists = usable.some(c => c.id === stored)
  session.activeChannelId = exists ? stored : usable[0]?.id ?? null

  session.blocked = await db.listBlocked()

  if (isDesktop) {
    try {
      session.transport = await invoke('db_get_transport')
    } catch {
      session.transport = 'nostr'
    }
  }

  if (isDesktop) {
    try {
      session.announceKey = await invoke('db_get_announce')
    } catch {
      session.announceKey = ''
    }
    try {
      session.contacts = await invoke('db_contacts')
      const personal = await invoke('db_personal_channel')
      session.personalChannelId = personal?.id ?? null
      if (personal) {
        session.personalPosts = await invoke('db_list_posts', { channelId: personal.id })
      }
    } catch {
      // Ohne Identität gibt es noch keine Pinnwand und keine Kontakte.
    }
  }

  if (isDesktop) {
    await refreshNostr()
    await subscribeIncoming()
  }

  await loadPosts()
  await loadNews()
  session.ready = true

  // Nur beim aktiven Transport verbinden.
  if (isDesktop && session.transport === 'usenet' && session.server?.host) {
    if (await connect()) {
      await syncNntp()
      session.status = ''
    }
  }
}

let unwatchNostr = null
let unwatchRefresh = null

async function subscribeIncoming() {
  if (unwatchNostr) return
  const { listen } = await import('@tauri-apps/api/event')
  unwatchNostr = await listen('nostr:incoming', async () => {
    await loadPosts()
    // Kommentare auf der eigenen Seite landen in der persönlichen Pinnwand.
    if (session.view === 'home') await loadPersonal()
  })
  // „Jetzt abgleichen“ aus dem Tray-Menü.
  unwatchRefresh = await listen('hono:refresh', async () => {
    await refreshNow()
  })
}

export async function refreshNostr() {
  if (!isDesktop) return
  try {
    const [status, relays] = await Promise.all([
      invoke('nostr_status'),
      getDB().then(db => db.listRelays()),
    ])
    session.nostr = {
      hasIdentity: status.has_identity,
      npub: status.npub,
      public: status.public,
      relays: status.relays,
      subscribedGroups: status.subscribed_groups,
    }
    session.relays = relays
  } catch (error) {
    fail(errorText(error))
  }
}

export async function generateIdentity() {
  const result = await invoke('nostr_generate_identity')
  await refreshNostr()
  return result
}

export async function importIdentity(secret) {
  const npub = await invoke('nostr_import_identity', { secret })
  await refreshNostr()
  return npub
}

export async function exportIdentity() {
  return invoke('nostr_export_identity')
}

export async function addRelay(url) {
  const db = await getDB()
  const relay = await db.addRelay(url)
  await refreshNostr()
  return relay
}

export async function removeRelay(id) {
  const db = await getDB()
  await db.removeRelay(id)
  await refreshNostr()
}

export async function setRelayEnabled(id, canRead, canWrite) {
  const db = await getDB()
  await db.setRelayEnabled(id, canRead, canWrite)
  await refreshNostr()
}

export async function createNostrGroup({ name, displayName, description, public: isPublic }) {
  const channel = await invoke('nostr_create_group', {
    name,
    displayName: displayName || null,
    description: description || null,
    public: !!isPublic,
  })
  await refreshChannels()
  await selectChannel(channel.id)
  await refreshNostr()
  return channel
}

/// Schlägt eine Gruppen-ID vor: Slug aus dem Anzeigenamen plus Zufallssuffix.
/// Rechnet lokal in Rust, ohne Netz.
export async function suggestGroupId(displayName) {
  if (!isDesktop) {
    // Browser-Entwicklungsmodus: gleiche Form, nur ohne echten Zufall.
    const slug = String(displayName || '')
      .toLowerCase()
      .replace(/[äöüß]/g, ch => ({ ä: 'ae', ö: 'oe', ü: 'ue', ß: 'ss' })[ch])
      .replace(/[^a-z0-9]+/g, '-')
      .replace(/^-+|-+$/g, '')
      .slice(0, 24) || 'gruppe'
    return `${slug}-${Math.random().toString(36).slice(2, 10).padEnd(8, '0')}`
  }
  return invoke('nostr_new_group_id', { displayName: displayName || null })
}

/// Kurzform einer Gruppen-ID für Listen: `…-k3m9p2q7`. Die vollständige ID
/// bleibt in den Details; hier zählt nur, was zwei Gruppen unterscheidet.
export function shortGroupId(id) {
  if (!id || id.length <= 12) return id
  return `…${id.slice(-9)}`
}

export async function joinNostrGroup(name) {
  const channel = await invoke('nostr_join_group', { name })
  await refreshChannels()
  // Technische Kanäle nicht als Chat öffnen; sie bleiben in der Seitenleiste
  // unsichtbar, sonst stünde dort rohes JSON.
  if (!INTERNAL_GROUPS.has(name)) await selectChannel(channel.id)
  await refreshNostr()
  return channel
}

export async function refreshBlocked() {
  const db = await getDB()
  session.blocked = await db.listBlocked()
}

export async function blockGroup(pattern) {
  const db = await getDB()
  await db.blockGroup(pattern)
  await refreshBlocked()
}

export async function unblockGroup(pattern) {
  const db = await getDB()
  await db.unblockGroup(pattern)
  await refreshBlocked()
}

/// Wildmat (`*`, `?`) gegen einen Gruppennamen, ohne Beachtung der Schreibweise.
export function isBlocked(name, patterns = session.blocked) {
  const target = String(name).toLowerCase()
  return patterns.some(pattern => {
    const source = String(pattern)
      .trim()
      .toLowerCase()
      .replace(/[.+^${}()|[\]\\]/g, '\\$&')
      .replace(/\*/g, '.*')
      .replace(/\?/g, '.')
    if (!source) return false
    try {
      return new RegExp(`^${source}$`).test(target)
    } catch {
      return false
    }
  })
}

export function copyText(text) {
  return navigator.clipboard?.writeText(text)
}

export async function saveProfile(profile) {
  const db = await getDB()
  await db.saveProfile(profile)
  session.profile = await db.getProfile()
}

export async function refreshChannels() {
  const db = await getDB()
  session.channels = await db.listChannels()

  // Technische Kanäle und Chats taugen nicht als Startansicht.
  const usable = session.channels.filter(
    c =>
      c.transport === session.transport &&
      c.scope === 'group' &&
      !INTERNAL_GROUPS.has(c.name),
  )
  if (!usable.some(c => c.id === session.activeChannelId)) {
    session.activeChannelId = usable[0]?.id ?? null
    session.replyTo = null
    await loadPosts()
  }
}

export async function loadPosts() {
  if (session.activeChannelId == null) {
    session.posts = []
    return
  }
  const db = await getDB()
  session.posts = await db.listPosts(session.activeChannelId)
}

export async function selectChannel(id) {
  const target = session.channels.find(channel => channel.id === id)
  if (!target || target.transport !== session.transport) {
    fail(t('error.otherTransport'))
    return
  }
  if (session.activeChannelId === id) return
  session.activeChannelId = id
  session.replyTo = null
  localStorage.setItem(ACTIVE_KEY, String(id))
  await loadPosts()
}

export async function subscribe(name, displayName = null, description = null, transport = 'nntp', visibility = 'public') {
  const db = await getDB()
  const channel = await db.subscribeChannel(name, displayName, description, transport, visibility)
  await refreshChannels()
  await selectChannel(channel.id)
  return channel
}

export async function unsubscribe(id) {
  const db = await getDB()
  await db.unsubscribeChannel(id)
  if (session.activeChannelId === id) {
    session.activeChannelId = null
  }
  await refreshChannels()
}

export async function connect() {
  if (!isDesktop) {
    fail(t('error.desktopOnly'))
    return false
  }
  session.busy = true
  try {
    const info = await invoke('nntp_connect')
    session.connection = { connected: true, ...info }
    notify(
      !info.can_post
        ? t('toast.connectedNoPost')
        : info.tls
          ? t('toast.connectedTls')
          : t('toast.connected'),
    )
    return true
  } catch (error) {
    session.connection.connected = false
    fail(errorText(error))
    return false
  } finally {
    session.busy = false
  }
}

export async function disconnect() {
  if (!isDesktop) return
  try {
    await invoke('nntp_disconnect')
  } catch {
    // Beim Trennen ist ein Fehler nicht relevant.
  }
  session.connection = { connected: false, tls: false, canPost: false, greeting: '' }
}

async function ensureConnected() {
  if (session.connection.connected) return true
  return connect()
}

export async function sync(limit = 50) {
  if (session.activeChannelId == null) {
    fail(t('error.pickGroup'))
    return
  }
  if (activeChannel.value?.transport === 'nostr') {
    await syncNostr()
    return
  }
  await syncNntp(limit)
}

async function syncNostr() {
  session.busy = true
  try {
    await invoke('nostr_restart')
    await refreshNostr()
    notify(t('toast.relayRenewed'))
  } catch (error) {
    fail(errorText(error))
  } finally {
    session.busy = false
  }
}

/// Lädt je nach Transport neue Daten: bei Nostr die Relais-Abos erneuern und
/// das Verzeichnis holen, bei Usenet den gewählten Kanal abgleichen.
/// Hängt am Tray-Eintrag „Jetzt abgleichen“ und am Hamburger-Menü.
export async function refreshNow() {
  if (!isDesktop) return
  if (session.transport === 'usenet') {
    await syncNntp()
    return
  }

  session.busy = true
  try {
    await invoke('nostr_refresh')
    await refreshNostr()
    await refreshChannels()
    await loadPosts()
    await loadNews()
    await loadDirectory()
    await loadContacts()
    notify(t('toast.refreshed'))
  } catch (error) {
    fail(errorText(error))
  } finally {
    session.busy = false
  }
}

export async function syncNntp(limit = 50) {
  if (session.activeChannelId == null) {
    fail(t('error.pickGroup'))
    return
  }
  if (!(await ensureConnected())) return

  session.busy = true
  try {
    const result = await invoke('nntp_sync_channel', {
      channelId: session.activeChannelId,
      limit,
    })
    await loadPosts()
    await refreshChannelsQuiet()
    notify(t('toast.synced', { stored: result.stored, fetched: result.fetched }))
  } catch (error) {
    fail(errorText(error))
  } finally {
    session.busy = false
  }
}

async function refreshChannelsQuiet() {
  const db = await getDB()
  session.channels = await db.listChannels()
}

export function setReplyTo(post) {
  // In einer Direktnachricht gibt es nur ein Gespräch; ein Antwortbezug
  // würde nur verwirren und ändert am Empfänger nichts.
  if (activeChannel.value?.scope === 'dm') return
  session.replyTo = post
}

export function clearReplyTo() {
  session.replyTo = null
}

export async function post(body, subject = null) {
  if (session.activeChannelId == null) {
    fail(t('error.pickGroup'))
    return false
  }

  if (activeChannel.value?.scope === 'dm') {
    session.replyTo = null
    return postDm(body)
  }

  if (activeChannel.value?.transport === 'nostr') {
    return postNostr(body)
  }

  if (!(await ensureConnected())) return false

  session.busy = true
  try {
    await invoke('nntp_post', {
      channelId: session.activeChannelId,
      subject,
      body,
      replyTo: session.replyTo?.message_id ?? null,
    })
    session.replyTo = null
    await loadPosts()
    notify(t('toast.messageSent'))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  } finally {
    session.busy = false
  }
}

async function postNostr(body) {
  if (!session.nostr.hasIdentity) {
    fail(t('error.needIdentity'))
    return false
  }
  if (!session.relays.some(relay => relay.can_write)) {
    fail(t('error.noRelayToSend'))
    return false
  }

  session.busy = true
  try {
    await invoke('nostr_post', {
      channelId: session.activeChannelId,
      body,
      replyTo: session.replyTo?.message_id ?? null,
    })
    session.replyTo = null
    await loadPosts()
    notify(t('toast.messageSent'))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  } finally {
    session.busy = false
  }
}

export async function fetchServerGroups(filter = '') {
  if (!(await ensureConnected())) return []
  const trimmed = filter.trim()
  return invoke('nntp_list_groups', {
    filter: trimmed ? `*${trimmed}*` : null,
  })
}

// ---------------------------------------------------------------- Startseite

export async function loadNews(limit = 60) {
  if (!isDesktop) return
  try {
    const payload = await invoke('db_news', { limit })
    session.news = payload.items
    session.newsSince = payload.since
  } catch {
    session.news = []
  }
}

/// Setzt „letzter Besuch“ auf jetzt. Danach ist die Startseite leer,
/// bis jemand Neues schreibt.
export async function markVisited() {
  if (!isDesktop) return
  try {
    session.newsSince = await invoke('db_mark_visited')
    session.news = []
  } catch {
    /* nicht kritisch */
  }
}

// ---------------------------------------------------------------- Persönliche Seite

export async function loadPersonal() {
  if (!isDesktop) return []
  try {
    const personal = await invoke('db_personal_channel')
    session.personalChannelId = personal?.id ?? null
    if (!personal) {
      session.personalPosts = []
      return []
    }
    session.personalPosts = await invoke('db_list_posts', { channelId: personal.id })
    return session.personalPosts
  } catch {
    session.personalPosts = []
    return []
  }
}

export async function postPersonal(body) {
  const text = body.trim()
  if (!text) return false
  if (!session.nostr.hasIdentity) {
    fail(t('error.needIdentity'))
    return false
  }
  session.busy = true
  try {
    await invoke('nostr_post_personal', { body: text })
    await loadPersonal()
    await loadNews()
    notify(t('toast.ownPublished'))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  } finally {
    session.busy = false
  }
}

/// Kommentiert einen Beitrag der eigenen Seite (oder einen Kommentar darauf).
export async function postComment(postId, body) {
  const text = body.trim()
  if (!text) return false
  if (!session.nostr.hasIdentity) {
    fail(t('error.needIdentity'))
    return false
  }
  try {
    await invoke('nostr_comment', { postId, body: text })
    await loadPersonal()
    notify(t('toast.commentSent'))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  }
}

export async function publishProfile() {
  try {
    const outcomes = await invoke('nostr_publish_profile')
    const accepted = outcomes.filter(entry => entry.ok).length
    if (accepted === 0) {
      fail(t('toast.noRelayAccepted'))
      return false
    }
    notify(tn('toast.profilePublished', accepted))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  }
}

// ---------------------------------------------------------------- Kontakte und Reaktionen

export async function loadContacts() {
  if (!isDesktop) return
  try {
    session.contacts = await invoke('db_contacts')
  } catch {
    session.contacts = []
  }
}

export function selectContact(contact) {
  session.selectedContact = contact
  session.view = 'contacts'
}

export async function fetchAuthor(publicKey, limit = 30) {
  return invoke('nostr_fetch_author', { publicKey, limit })
}

export async function reactionsFor(postId) {
  if (!isDesktop) return []
  try {
    return await invoke('db_reactions', { postId })
  } catch {
    return []
  }
}

export async function react(postId, emoji) {
  try {
    return await invoke('nostr_react', { postId, emoji })
  } catch (error) {
    fail(errorText(error))
    return false
  }
}

// ---------------------------------------------------------------- Transport

/// Abos für die Seitenleiste: nur Gruppen, keine Pinnwand und keine Chats.
/// `hono-groups` ist eine Nachrichtenliste für das Verzeichnis, kein Gespräch –
/// erreichbar über „Öffentliche Gruppen“.
export const visibleChannels = computed(() =>
  session.channels.filter(
    channel =>
      channel.transport === session.transport &&
      channel.scope === 'group' &&
      !INTERNAL_GROUPS.has(channel.name),
  ),
)

/// Laufende Direktnachrichten.
export const dmThreads = computed(() =>
  session.channels.filter(channel => channel.scope === 'dm'),
)

export async function setTransport(next) {
  if (!['nostr', 'usenet'].includes(next)) return session.transport
  if (!isDesktop) {
    session.transport = next
    return next
  }

  session.busy = true
  try {
    session.transport = await invoke('db_set_transport', { transport: next })

    // Alles, was zum alten Transport gehört, verlässt die Oberfläche.
    session.replyTo = null
    session.posts = []
    session.activeChannelId = null
    session.selectedContact = null
    session.personalPosts = []
    session.directory = []
    if (session.view === 'contacts' && next !== 'nostr') {
      session.view = 'home'
    }

    await refreshChannels()
    await loadNews()
    await loadDirectory()
    if (next === 'nostr') {
      await loadPersonal()
      await loadContacts()
    }
    session.connection = {
      connected: false,
      tls: false,
      canPost: false,
      greeting: '',
    }
    if (next === 'usenet' && session.server?.host) {
      await connect()
    }
    notify(t(next === 'nostr' ? 'toast.transportNostr' : 'toast.transportUsenet'))
    return session.transport
  } catch (error) {
    fail(errorText(error))
    return session.transport
  } finally {
    session.busy = false
  }
}

// ---------------------------------------------------------------- Verzeichnis und Reaktionen

/// Gruppen, die hono selbst mitbringt. Sie stehen immer im Verzeichnis,
/// damit man sie nach dem Abbestellen dort wiederfindet.
const BUILTIN_DIRECTORY = [
  { id: 'hono-announce', nameKey: 'directory.builtinAnnounce', aboutKey: 'directory.builtinAnnounceAbout' },
  { id: 'hono-groups', nameKey: 'directory.builtinDirectory', aboutKey: 'directory.builtinDirectoryAbout' },
]

/// Liest die öffentlich eingetragenen Gruppen aus dem Verzeichnis-Kanal.
/// Mit `refresh` werden die Einträge vorher direkt von den Relais geholt.
export async function loadDirectory({ refresh = false } = {}) {
  if (!isDesktop || session.transport !== 'nostr') {
    session.directory = []
    return []
  }

  if (refresh) {
    try {
      await invoke('nostr_refresh')
    } catch (error) {
      fail(errorText(error))
    }
  }

  const builtins = BUILTIN_DIRECTORY.map(entry => ({
    id: entry.id,
    name: t(entry.nameKey),
    about: t(entry.aboutKey),
    publisher: '',
    builtin: true,
    disputed: false,
  }))

  const name = session.nostr.directoryGroup || 'hono-groups'
  let channel = session.channels.find(
    entry => entry.name === name && entry.transport === 'nostr',
  )

  try {
    const db = await getDB()
    // Das Verzeichnis ist Infrastruktur: lesbar, auch wenn der Kanal in der
    // Seitenleiste abbestellt wurde und deshalb nicht in session.channels steht.
    if (!channel) {
      const all = await db.listAllChannels()
      channel = all.find(entry => entry.name === name && entry.transport === 'nostr')
    }
    if (!channel) {
      session.directory = builtins
      return session.directory
    }

    const posts = await db.listPosts(channel.id)
    const entries = new Map()
    for (const post of posts) {
      let data
      try {
        data = JSON.parse(post.body)
      } catch {
        continue
      }
      if (!data || typeof data.id !== 'string' || !data.id.trim()) continue
      const id = data.id

      const current = entries.get(id)
      // Später geschriebene Einträge überschreiben ältere; bei gleichem
      // Zeitstempel gewinnt der zuletzt eingetroffene.
      if (current && current.date && post.date && post.date < current.date) continue
      entries.set(id, {
        id,
        name: data.name || id,
        about: data.about || '',
        publisher: post.author_address || '',
        date: post.date || '',
        builtin: false,
        disputed: false,
      })
    }

    const fetched = [...entries.values()].filter(
      entry => !BUILTIN_DIRECTORY.some(builtin => builtin.id === entry.id),
    )

    // Namensstreit: derselbe Anzeigename mit verschiedenen IDs. Das ist der
    // realistische Fall – IDs sind zufällig, Namen sind es nicht. Beide bleiben
    // sichtbar, damit man am Herausgeber erkennt, welcher gemeint ist.
    const byName = new Map()
    for (const entry of fetched) {
      const key = entry.name.trim().toLowerCase()
      if (!byName.has(key)) byName.set(key, new Set())
      byName.get(key).add(entry.id)
    }
    for (const entry of fetched) {
      entry.disputed = byName.get(entry.name.trim().toLowerCase()).size > 1
    }

    fetched.sort((a, b) => a.name.localeCompare(b.name, 'de'))
    session.directory = [...builtins, ...fetched]
    return session.directory
  } catch {
    session.directory = builtins
    return builtins
  }
}

/// Holt Reaktionen anderer Personen zu den sichtbaren Beiträgen.
export async function loadForeignReactions() {
  if (!isDesktop || session.transport !== 'nostr') return 0
  const ids = session.posts.map(post => post.id)
  if (!ids.length) return 0
  try {
    return await invoke('nostr_fetch_reactions', { postIds: ids })
  } catch {
    return 0
  }
}

/// Holt Steckbriefe für die sichtbaren Autoren. Gibt die Zahl der
/// nachgetragenen Namen zurück.
export async function loadProfiles() {
  if (!isDesktop || session.transport !== 'nostr') return 0
  const keys = [
    ...new Set(
      session.posts
        .map(post => post.author_address)
        .filter(address => address && address.length === 64),
    ),
  ]
  if (!keys.length) return 0
  try {
    const added = await invoke('nostr_fetch_profiles', { publicKeys: keys })
    // Avatare stehen im Profil-Cache; die Kontaktkarten sollen sie sofort zeigen.
    await loadContacts()
    return added
  } catch {
    return 0
  }
}

/// Avatar zu einer Adresse: eigenes Profil oder Kontaktliste (Profil-Cache).
export function avatarFor(address, isOwn = false) {
  if (isOwn) return session.profile.avatar || ''
  if (!address) return ''
  return session.contacts.find(entry => entry.address === address)?.avatar || ''
}

// ---------------------------------------------------------------- Direktnachrichten

/// Öffnet den Chat mit einem Gegenüber (Pubkey) und zeigt ihn an.
export async function openDm(counterpart, displayName = null) {
  if (!isDesktop) {
    fail('Direktnachrichten funktionieren nur in der Desktop-App')
    return null
  }
  session.busy = true
  try {
    const channel = await invoke('nostr_open_dm', { counterpart, displayName })
    await refreshChannels()
    session.activeChannelId = channel.id
    localStorage.setItem(ACTIVE_KEY, String(channel.id))
    session.replyTo = null
    session.view = 'dm'
    await loadPosts()
    return channel
  } catch (error) {
    fail(errorText(error))
    return null
  } finally {
    session.busy = false
  }
}

async function postDm(body) {
  const channel = activeChannel.value
  if (!session.nostr.hasIdentity) {
    fail('Bitte zuerst in den Einstellungen eine Nostr-Identität erzeugen')
    return false
  }

  session.busy = true
  try {
    await invoke('nostr_send_dm', { counterpart: channel.name, body })
    await loadPosts()
    notify('Nachricht gesendet')
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  } finally {
    session.busy = false
  }
}

export async function saveAnnounceKey(value) {
  await invoke('db_set_announce', { value })
  session.announceKey = String(value || '').trim()
}
