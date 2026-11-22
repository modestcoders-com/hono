<script setup>
import { ref } from 'vue'
import { errorText, invoke } from '../../../../services/api.js'
import { t } from '../../../../i18n/index.js'
import {
  addRelay,
  fail,
  notify,
  refreshNostr,
  removeRelay,
  session,
  setRelayEnabled,
} from '../../../../stores/session.js'

// Öffentliche, kostenlose Relais. Die Liste ist eine Vorauswahl, keine
// Empfehlung im juristischen Sinn – jedes Relais kann eigene Regeln haben.
const PRESETS = [
  { url: 'wss://relay.damus.io', key: 'relay.preset.damus' },
  { url: 'wss://nos.lol', key: 'relay.preset.nos' },
  { url: 'wss://relay.nostr.band', key: 'relay.preset.band' },
  { url: 'wss://relay.snort.social', key: 'relay.preset.snort' },
  { url: 'wss://cache1.primal.net', key: 'relay.preset.primal' },
  { url: 'wss://relay.nostr.info', key: 'relay.preset.info' },
  { url: 'wss://relay.wellorder.net', key: 'relay.preset.wellorder' },
  { url: 'wss://bitcoiner.social', key: 'relay.preset.bitcoiner' },
]

const CUSTOM = '__custom__'

const selected = ref(PRESETS[0].url)
const customUrl = ref('')
const relayBusy = ref(false)

function chosenUrl() {
  return selected.value === CUSTOM ? customUrl.value.trim() : selected.value
}

async function submitRelay() {
  const url = chosenUrl()
  if (!url) return
  relayBusy.value = true
  try {
    const relay = await addRelay(url)
    if (selected.value === CUSTOM) customUrl.value = ''
    notify(t('toast.relayAdded', { url: relay.url }))
    if (session.nostr.hasIdentity) {
      await invoke('nostr_restart')
      await refreshNostr()
    }
  } catch (error) {
    fail(errorText(error))
  } finally {
    relayBusy.value = false
  }
}

async function dropRelay(relay) {
  try {
    await removeRelay(relay.id)
    notify(t('toast.relayRemoved', { url: relay.url }))
  } catch (error) {
    fail(errorText(error))
  }
}

async function toggleRelay(relay, field) {
  try {
    const canRead = field === 'read' ? !relay.can_read : relay.can_read
    const canWrite = field === 'write' ? !relay.can_write : relay.can_write
    await setRelayEnabled(relay.id, canRead, canWrite)
  } catch (error) {
    fail(errorText(error))
  }
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('relay.title') }}</h4>
    <p class="settings-note">{{ t('relay.note') }}</p>

    <div class="settings-row">
      <label for="relay-preset">{{ t('relay.preset') }}</label>
      <select id="relay-preset" v-model="selected">
        <option v-for="preset in PRESETS" :key="preset.url" :value="preset.url">
          {{ preset.url }} — {{ t(preset.key) }}
        </option>
        <option :value="CUSTOM">{{ t('relay.custom') }}</option>
      </select>
    </div>

    <div v-if="selected === CUSTOM" class="group-search">
      <input
        v-model="customUrl"
        class="form-control"
        type="text"
        :placeholder="t('relay.customPlaceholder')"
        @keydown.enter.prevent="submitRelay"
      />
    </div>

    <div class="settings-actions">
      <button class="btn btn-primary" :disabled="relayBusy || !chosenUrl()" @click="submitRelay">
        <span class="icon icon-plus" /> {{ t('relay.add') }}
      </button>
    </div>

    <ul class="relay-list">
      <li v-for="relay in session.relays" :key="relay.id" class="relay-item">
        <span class="relay-url">{{ relay.url }}</span>
        <label class="relay-flag">
          <input type="checkbox" :checked="relay.can_read" @change="toggleRelay(relay, 'read')" />
          {{ t('relay.read') }}
        </label>
        <label class="relay-flag">
          <input type="checkbox" :checked="relay.can_write" @change="toggleRelay(relay, 'write')" />
          {{ t('relay.write') }}
        </label>
        <button class="icon icon-cancel" :title="t('relay.remove')" @click="dropRelay(relay)" />
      </li>
      <li v-if="session.relays.length === 0" class="relay-empty">
        {{ t('relay.empty') }}
      </li>
    </ul>

    <p class="settings-note">
      {{ t('relay.moreLists') }}
      <code>github.com/sesseor/nostr-relays-list</code>.
    </p>
  </section>
</template>
