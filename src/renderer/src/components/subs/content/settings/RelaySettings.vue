<script setup>
import { ref } from 'vue'
import { errorText, invoke } from '../../../../services/api.js'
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
  { url: 'wss://relay.damus.io', note: 'groß, viel Verkehr' },
  { url: 'wss://nos.lol', note: 'groß, stabil' },
  { url: 'wss://relay.nostr.band', note: 'gut für Suche' },
  { url: 'wss://relay.snort.social', note: 'bekannter Client-Relay' },
  { url: 'wss://cache1.primal.net', note: 'Primal-Cache' },
  { url: 'wss://relay.nostr.info', note: 'älter, ruhig' },
  { url: 'wss://relay.wellorder.net', note: 'klein, Community' },
  { url: 'wss://bitcoiner.social', note: 'Bitcoin-Community' },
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
    notify(`Relais hinzugefügt: ${relay.url}`)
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
    notify(`Relais entfernt: ${relay.url}`)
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
    <h4>Relais</h4>
    <p class="settings-note">
      Dein Client schickt jede Nachricht an alle Relais und liest von allen.
      Fällt eines aus, merkt man das nicht, solange ein anderes antwortet.
    </p>

    <div class="settings-row">
      <label for="relay-preset">Vorauswahl</label>
      <select id="relay-preset" v-model="selected">
        <option v-for="preset in PRESETS" :key="preset.url" :value="preset.url">
          {{ preset.url }} — {{ preset.note }}
        </option>
        <option :value="CUSTOM">Eigene Adresse …</option>
      </select>
    </div>

    <div v-if="selected === CUSTOM" class="group-search">
      <input
        v-model="customUrl"
        class="form-control"
        type="text"
        placeholder="relay.example.org oder wss://…"
        @keydown.enter.prevent="submitRelay"
      />
    </div>

    <div class="settings-actions">
      <button class="btn btn-primary" :disabled="relayBusy || !chosenUrl()" @click="submitRelay">
        <span class="icon icon-plus" /> Relais hinzufügen
      </button>
    </div>

    <ul class="relay-list">
      <li v-for="relay in session.relays" :key="relay.id" class="relay-item">
        <span class="relay-url">{{ relay.url }}</span>
        <label class="relay-flag">
          <input type="checkbox" :checked="relay.can_read" @change="toggleRelay(relay, 'read')" />
          lesen
        </label>
        <label class="relay-flag">
          <input type="checkbox" :checked="relay.can_write" @change="toggleRelay(relay, 'write')" />
          senden
        </label>
        <button class="icon icon-cancel" title="Relais entfernen" @click="dropRelay(relay)" />
      </li>
      <li v-if="session.relays.length === 0" class="relay-empty">
        Noch kein Relais eingerichtet.
      </li>
    </ul>

    <p class="settings-note">
      Ausführliche Listen pflegt die Community, z. B.
      <code>github.com/sesseor/nostr-relays-list</code>.
    </p>
  </section>
</template>
