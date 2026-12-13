<script setup>
import { computed, ref } from 'vue'
import { t, tn } from '../../../../i18n/index.js'
import {
  blockGroup,
  createNostrGroup,
  fetchServerGroups,
  isBlocked,
  joinNostrGroup,
  shortGroupId,
  suggestGroupId,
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
const idAdvanced = ref(false)
// Sobald jemand die ID selbst anfasst, wird sie nicht mehr automatisch ersetzt.
const idTouched = ref(false)
const channels = computed(() => visibleChannels.value)

const joinId = ref('')
const creating = ref(false)
const createError = ref('')
const hiddenCount = ref(0)

async function hide(group) {
  await blockGroup(group.name)
  groups.value = groups.value.filter(entry => entry.name !== group.name)
  hiddenCount.value += 1
}

/// Vorschlag aus dem Anzeigenamen. Neue Zufallsziffern bei jedem Aufruf.
async function suggestId() {
  try {
    groupName.value = await suggestGroupId(groupDisplay.value.trim())
    idTouched.value = false
  } catch (error) {
    createError.value = error?.message || String(error)
  }
}

async function onDisplayBlur() {
  if (!idTouched.value && !groupName.value.trim() && groupDisplay.value.trim()) {
    await suggestId()
  }
}

async function createGroup() {
  createError.value = ''
  // Anzeigename ist der Normalfall. Wer nur eine ID eintippt, bekommt sie als
  // Anzeigenamen – besser als eine leere Gruppe.
  const display = groupDisplay.value.trim() || groupName.value.trim()
  if (!display) {
    createError.value = t('groups.displayMissing')
    return
  }
  creating.value = true
  try {
    // Ohne eigene ID entsteht sie aus dem Anzeigenamen plus Zufallssuffix.
    if (!groupName.value.trim()) await suggestId()
    await createNostrGroup({
      name: groupName.value.trim(),
      displayName: display,
      description: groupAbout.value.trim(),
      public: groupPublic.value,
    })
    groupName.value = ''
    groupDisplay.value = ''
    groupAbout.value = ''
    idAdvanced.value = false
    idTouched.value = false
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
    searchError.value = t('groups.searchNeeded')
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
    <div class="groups-section-label">{{ t('groups.subscribed') }}</div>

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
            <span
              v-if="channel.transport === 'nostr'"
              class="visibility-badge"
              :class="channel.visibility"
            >{{ channel.visibility === 'private' ? t('groups.private') : t('groups.public') }}</span>
            <code v-if="channel.transport === 'nostr'" :title="channel.name">{{ shortGroupId(channel.name) }}</code>
            <template v-else>{{ channel.name }}</template>
          </p>
        </div>
        <button
          class="group-action icon icon-cancel"
          :title="t('groups.unsubscribe')"
          @click.stop="remove(channel)"
        />
      </li>
      <li v-if="channels.length === 0" class="list-group-item empty-state">
        <div class="media-body">
          <strong>{{ t('groups.noneSubscribed') }}</strong>
          <p v-if="session.transport === 'nostr'">{{ t('groups.noneSubscribedNostr') }}</p>
          <p v-else>{{ t('groups.noneSubscribedUsenet') }}</p>
        </div>
      </li>
    </ul>

    <div v-if="session.transport === 'nostr'" class="groups-section-label">
      {{ t('groups.own') }}
      <button class="groups-add" :title="t('groups.newGroup')" @click="showNostrForm = !showNostrForm">
        {{ showNostrForm ? '−' : '+' }}
      </button>
    </div>

    <div v-if="session.transport === 'nostr' && showNostrForm" class="nostr-form">
      <input
        v-model="groupDisplay"
        class="form-control"
        type="text"
        :placeholder="t('groups.displayNamePlaceholder')"
        @blur="onDisplayBlur"
      />
      <input v-model="groupAbout" class="form-control" type="text" :placeholder="t('groups.aboutPlaceholder')" />

      <div class="group-id-row">
        <code class="group-id-chip" :title="groupName">{{ groupName || t('groups.idPending') }}</code>
        <button class="btn btn-default btn-mini" type="button" @click="suggestId">
          <span class="icon icon-arrows-ccw" /> {{ t('groups.reroll') }}
        </button>
      </div>
      <button class="group-id-toggle" type="button" @click="idAdvanced = !idAdvanced">
        {{ idAdvanced ? '−' : '+' }} {{ t('groups.idAdvanced') }}
      </button>
      <template v-if="idAdvanced">
        <input
          v-model="groupName"
          class="form-control"
          type="text"
          :placeholder="t('groups.idPlaceholder')"
          @input="idTouched = true"
        />
        <p class="group-hint">{{ t('groups.idHint') }}</p>
      </template>

      <label class="form-check">
        <input v-model="groupPublic" type="checkbox" />
        <span>{{ t('groups.publicEntry') }}</span>
      </label>
      <button class="btn btn-primary" :disabled="creating" @click="createGroup">
        <span class="icon icon-plus" /> {{ t('groups.create') }}
      </button>
      <div class="nostr-join">
        <input v-model="joinId" class="form-control" type="text" :placeholder="t('groups.joinPlaceholder')" />
        <button class="btn btn-default" :disabled="creating || !joinId.trim()" @click="joinGroup">
          {{ t('groups.join') }}
        </button>
      </div>
      <p v-if="createError" class="group-hint error">{{ createError }}</p>
      <p v-if="!session.nostr.hasIdentity" class="group-hint">{{ t('groups.needIdentity') }}</p>
    </div>

    <div v-if="session.transport === 'usenet'" class="groups-section-label">{{ t('groups.serverDirectory') }}</div>

    <div v-if="session.transport === 'usenet'" class="group-search">
      <input
        v-model="filter"
        class="form-control"
        type="text"
        :placeholder="t('groups.searchPlaceholder')"
        @keydown.enter.prevent="search"
      />
      <button class="btn btn-default" :disabled="loading" @click="search">
        <span class="icon" :class="loading ? 'icon-arrows-ccw' : 'icon-search'" />
        {{ loading ? t('groups.loading') : t('groups.search') }}
      </button>
    </div>

    <div class="groups-footer">
      <button class="groups-footer-btn" @click="openView('directory')">
        <span class="icon icon-globe" />
        {{ t('groups.findPublic') }}
      </button>
    </div>

    <template v-if="session.transport === 'usenet'">
    <p v-if="hiddenCount > 0" class="group-hint">
      {{ tn('groups.hiddenCount', hiddenCount) }}
    </p>
    <p v-if="searchError" class="group-hint error">{{ searchError }}</p>
    <p v-else-if="!session.connection.connected" class="group-hint">
      {{ t('groups.searchConnects') }}
    </p>

    <ul class="list-group group-list server-groups">
      <li v-for="group in groups" :key="group.name" class="list-group-item group-item">
        <div class="media-body">
          <strong>{{ group.name }}</strong>
          <p class="text-muted">{{ tn('groups.articles', group.high) }} · {{ group.status }}</p>
        </div>
        <button
          v-if="!isSubscribed(group.name)"
          class="btn btn-mini btn-primary"
          @click="add(group)"
        >
          <span class="icon icon-plus" /> {{ t('groups.subscribe') }}
        </button>
        <span v-else class="group-subscribed icon icon-check" :title="t('groups.subscribedMark')" />
        <button
          class="group-action group-hide"
          :title="t('groups.hide')"
          @click.stop="hide(group)"
        >
          <span class="icon icon-eye" />✕
        </button>
      </li>
      <li v-if="!loading && groups.length === 0 && !searchError" class="list-group-item empty-state">
        <div class="media-body">
          <strong>{{ t('groups.nothingLoaded') }}</strong>
          <p>{{ t('groups.nothingLoadedText') }}</p>
        </div>
      </li>
    </ul>
    </template>
  </div>
</template>
