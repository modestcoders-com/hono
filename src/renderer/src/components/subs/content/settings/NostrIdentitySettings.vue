<script setup>
import { ref } from 'vue'
import { errorText } from '../../../../services/api.js'
import {
  copyText,
  exportIdentity,
  fail,
  generateIdentity,
  importIdentity,
  notify,
  session,
} from '../../../../stores/session.js'

const secretInput = ref('')
const secretShown = ref('')
const importing = ref(false)
const showImport = ref(false)

async function createIdentity() {
  try {
    const result = await generateIdentity()
    secretShown.value = result.nsec
    notify('Identität erzeugt – sichere den geheimen Schlüssel')
  } catch (error) {
    fail(errorText(error))
  }
}

async function doImport() {
  if (!secretInput.value.trim()) return
  importing.value = true
  try {
    const npub = await importIdentity(secretInput.value.trim())
    secretInput.value = ''
    showImport.value = false
    notify(`Schlüssel importiert: ${npub.slice(0, 16)}…`)
  } catch (error) {
    fail(errorText(error))
  } finally {
    importing.value = false
  }
}

async function revealSecret() {
  try {
    secretShown.value = await exportIdentity()
  } catch (error) {
    fail(errorText(error))
  }
}

async function copy(value) {
  await copyText(value)
  notify('Kopiert')
}
</script>

<template>
  <section class="settings-block">
    <h4>Nostr-Identität</h4>
    <p class="settings-note">
      Bei Nostr gehörte der Account nie einem Server: der öffentliche Schlüssel ist
      deine Adresse, der geheime Schlüssel unterschreibt deine Nachrichten. Er bleibt
      in der App gespeichert und wird nie an ein Relais geschickt.
    </p>

    <div v-if="!session.nostr.hasIdentity" class="settings-actions">
      <button class="btn btn-primary" @click="createIdentity">
        <span class="icon icon-key" /> Identität erzeugen
      </button>
      <button class="btn btn-default" @click="showImport = !showImport">
        Vorhandenen Schlüssel einfügen
      </button>
    </div>

    <div v-else>
      <div class="settings-row">
        <label>Deine Adresse</label>
        <code class="identity-value">{{ session.nostr.npub }}</code>
        <button class="btn btn-default" title="Kopieren" @click="copy(session.nostr.npub)">
          Kopieren
        </button>
      </div>
      <div class="settings-actions">
        <button class="btn btn-default" @click="revealSecret">
          <span class="icon icon-lock-open" /> Geheimen Schlüssel anzeigen
        </button>
        <button class="btn btn-default" @click="showImport = !showImport">
          Anderen Schlüssel einfügen
        </button>
      </div>
    </div>

    <div v-if="secretShown" class="secret-warning">
      <strong>Geheimer Schlüssel – nur für dich</strong>
      <code class="identity-value">{{ secretShown }}</code>
      <div class="settings-actions">
        <button class="btn btn-default" @click="copy(secretShown)">Kopieren</button>
        <button class="btn btn-default" @click="secretShown = ''">Ausblenden</button>
      </div>
      <p class="settings-note">
        Wer diesen Schlüssel kennt, kann in deinem Namen schreiben. Sichere ihn
        getrennt von diesem Rechner und gib ihn nie an andere weiter.
      </p>
    </div>

    <div v-if="showImport" class="import-block">
      <p class="settings-note">
        Füge einen <code>nsec1…</code>-Schlüssel oder 64 Hex-Zeichen ein. Ein vorhandener
        Schlüssel wird ersetzt.
      </p>
      <textarea v-model="secretInput" rows="2" placeholder="nsec1…" class="settings-secret-input" />
      <div class="settings-actions">
        <button class="btn btn-primary" :disabled="importing" @click="doImport">
          {{ importing ? 'Importiert …' : 'Importieren' }}
        </button>
      </div>
    </div>
  </section>
</template>
