<script setup>
import { computed, ref } from 'vue'
import {
  blockGroup,
  createNostrGroup,
  fetchServerGroups,
  isBlocked,
  joinNostrGroup,
  loadDirectory,
  visibleChannels,
  openView,
  selectChannel,
  session,
  subscribe,
  unsubscribe,
  notify,
} from '../../../../stores/session.js'

const filter = ref('')
const groups = ref([])
const loading = ref(false)
const searchError = ref('')
const limit = 300

const showNostrForm = ref(false)
const groupName = ref('')
const groupDisplay = ref('')
const groupAbout = ref('')
const groupPublic = ref(true)
const channels = computed(() => visibleChannels.value)

const showDirectory = ref(false)

async function toggleDirectory() {
  showDirectory.value = !showDirectory.value
  if (showDirectory.value) await loadDirectory()
}

function isJoined(id) {
  return session.channels.some(channel => channel.name === id)
}

async function joinFromDirectory(entry) {
  try {
    await joinNostrGroup(entry.id)
    notify(`„${entry.name}“ beigetreten`)
  } catch (error) {
    createError.value = error?.message || String(error)
  }
}
const joinId = ref('')
const creating = ref(false)
const createError = ref('')
const hiddenCount = ref(0)

async function hide(group) {
  await blockGroup(group.name)
  groups.value = groups.value.filter(entry => entry.name !== group.name)
  hiddenCount.value += 1
}

async function createGroup() {
  createError.value = ''
  if (!groupName.value.trim()) {
    createError.value = 'Bitte eine Gruppen-ID angeben'
    return
  }
  creating.value = true
  try {
    await createNostrGroup({
      name: groupName.value.trim(),
      displayName: groupDisplay.value.trim(),
      description: groupAbout.value.trim(),
      public: groupPublic.value,
    })
    groupName.value = ''
    groupDisplay.value = ''
    groupAbout.value = ''
    showNostrForm.value = false
  } catch (error) {
    createError.value = error?.message || String(error)
  } finally {
    creating.value = false
  }
}

async function joinGroup() {
  createError.value = ''
  if (!joinId.value.trim()) return
  creating.value = true
  try {
    await joinNostrGroup(joinId.value.trim())
    joinId.value = ''
  } catch (error) {
    createError.value = error?.message || String(error)
  } finally {
    creating.value = false
  }
}

function isSubscribed(name) {
  return session.channels.some(channel => channel.name === name)
}

async function search() {
  // Ohne Begriff würde der Server seine komplette Liste schicken – nicht nötig.
  if (!filter.value.trim()) {
    searchError.value = 'Bitte einen Suchbegriff eingeben'
    return
  }
  loading.value = true
  searchError.value = ''
  try {
    const result = await fetchServerGroups(filter.value)
    const visible = result.filter(group => !isBlocked(group.name))
    groups.value = visible.slice(0, limit)
    hiddenCount.value = result.length - visible.length
  } catch (error) {
    searchError.value = error?.message || String(error)
    groups.value = []
  } finally {
    loading.value = false
  }
}

async function add(group) {
  await subscribe(group.name)
}

async function remove(channel) {
  await unsubscribe(channel.id)
}

async function open(channel) {
  await selectChannel(channel.id)
  openView('groups')
}
</script>

<template>
  <div class="groups-sidebar">
    <div class="groups-section-label">Abonniert</div>

    <ul class="list-group group-list">
      <li
        v-for="channel in channels"
        :key="channel.id"
        class="list-group-item group-item"
        :class="{ active: session.activeChannelId === channel.id }"
        @click="open(channel)"
      >
        <span class="status-indicator status-green" />
        <div class="media-body">
          <strong>{{ channel.display_name }}</strong>
          <p class="text-muted">
            <span class="transport-badge" :class="channel.transport">
              {{ channel.transport === 'nostr' ? 'Nostr' : 'Usenet' }}
            </span>
            {{ channel.name }}
          </p>
        </div>
        <button
          class="group-action icon icon-cancel"
          title="Gruppe abbestellen"
          @click.stop="remove(channel)"
        />
      </li>
      <li v-if="channels.length === 0" class="list-group-item empty-state">
        <div class="media-body">
          <strong>Keine Gruppe abonniert</strong>
          <p v-if="session.transport === 'nostr'">
            Lege oben eine eigene Gruppe an oder tritt einer bei.
          </p>
          <p v-else>Unten im Server-Verzeichnis suchen und abonnieren.</p>
        </div>
      </li>
    </ul>

    <div v-if="session.transport === 'nostr'" class="groups-section-label">
      Eigene Gruppen
      <button class="groups-add" title="Neue Gruppe" @click="showNostrForm = !showNostrForm">
        {{ showNostrForm ? '−' : '+' }}
      </button>
    </div>

    <div v-if="session.transport === 'nostr' && showNostrForm" class="nostr-form">
      <input v-model="groupName" class="form-control" type="text" placeholder="gruppen-id (a-z, 0-9, -)" />
      <input v-model="groupDisplay" class="form-control" type="text" placeholder="Anzeigename" />
      <input v-model="groupAbout" class="form-control" type="text" placeholder="Beschreibung (optional)" />
      <label class="form-check">
        <input v-model="groupPublic" type="checkbox" />
        <span>Öffentlich ins Gruppenverzeichnis eintragen</span>
      </label>
      <button class="btn btn-primary" :disabled="creating" @click="createGroup">
        <span class="icon icon-plus" /> Gruppe anlegen
      </button>
      <div class="nostr-join">
        <input v-model="joinId" class="form-control" type="text" placeholder="vorhandener Gruppen-ID beitreten" />
        <button class="btn btn-default" :disabled="creating || !joinId.trim()" @click="joinGroup">
          Beitreten
        </button>
      </div>
      <p v-if="createError" class="group-hint error">{{ createError }}</p>
      <p v-if="!session.nostr.hasIdentity" class="group-hint">
        Für eigene Gruppen braucht es zuerst eine Nostr-Identität in den Einstellungen.
      </p>
    </div>

    <div v-if="session.transport === 'nostr'" class="groups-section-label">
      Gruppenverzeichnis
      <button class="groups-add" title="Anzeigen" @click="toggleDirectory">
        {{ showDirectory ? '−' : '+' }}
      </button>
    </div>

    <div v-if="session.transport === 'nostr' && showDirectory" class="directory-list">
      <div v-for="entry in session.directory" :key="entry.id" class="directory-entry">
        <div class="directory-text">
          <strong>{{ entry.name }}</strong>
          <small>{{ entry.id }}</small>
          <p v-if="entry.about">{{ entry.about }}</p>
        </div>
        <button
          v-if="!isJoined(entry.id)"
          class="btn btn-mini btn-primary"
          @click="joinFromDirectory(entry)"
        >
          Beitreten
        </button>
        <span v-else class="group-subscribed icon icon-check" title="Beigetreten" />
      </div>
      <p v-if="!session.directory.length" class="group-hint">
        Noch keine Einträge erhalten. Das Verzeichnis füllt sich, sobald jemand
        eine Gruppe öffentlich einträgt.
      </p>
    </div>

    <div v-if="session.transport === 'usenet'" class="groups-section-label">Server-Verzeichnis</div>

    <div v-if="session.transport === 'usenet'" class="group-search">
      <input
        v-model="filter"
        class="form-control"
        type="text"
        placeholder="z. B. chat, test, german"
        @keydown.enter.prevent="search"
      />
      <button class="btn btn-default" :disabled="loading" @click="search">
        <span class="icon" :class="loading ? 'icon-arrows-ccw' : 'icon-search'" />
        {{ loading ? 'Lädt' : 'Suchen' }}
      </button>
    </div>

    <template v-if="session.transport === 'usenet'">
    <p v-if="hiddenCount > 0" class="group-hint">
      {{ hiddenCount }} ausgeblendete Gruppen. Verwaltung in den Einstellungen.
    </p>
    <p v-if="searchError" class="group-hint error">{{ searchError }}</p>
    <p v-else-if="!session.connection.connected" class="group-hint">
      Die Suche verbindet sich automatisch mit dem konfigurierten Server.
    </p>

    <ul class="list-group group-list server-groups">
      <li v-for="group in groups" :key="group.name" class="list-group-item group-item">
        <div class="media-body">
          <strong>{{ group.name }}</strong>
          <p class="text-muted">{{ group.high }} Artikel · {{ group.status }}</p>
        </div>
        <button
          v-if="!isSubscribed(group.name)"
          class="btn btn-mini btn-primary"
          @click="add(group)"
        >
          <span class="icon icon-plus" /> Abonnieren
        </button>
        <span v-else class="group-subscribed icon icon-check" title="Abonniert" />
        <button
          class="group-action group-hide"
          title="Diese Gruppe ausblenden"
          @click.stop="hide(group)"
        >
          <span class="icon icon-eye" />✕
        </button>
      </li>
      <li v-if="!loading && groups.length === 0 && !searchError" class="list-group-item empty-state">
        <div class="media-body">
          <strong>Nichts geladen</strong>
          <p>Suchbegriff eingeben oder direkt suchen lassen.</p>
        </div>
      </li>
    </ul>
    </template>
  </div>
</template>
