<script setup>
import { ref } from 'vue'
import { errorText } from '../../../../services/api.js'
import { t } from '../../../../i18n/index.js'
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
    notify(t('toast.identityCreated'))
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
    notify(t('toast.keyImported', { npub: `${npub.slice(0, 16)}…` }))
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
  notify(t('toast.copied'))
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('nostr.title') }}</h4>
    <p class="settings-note">{{ t('nostr.note') }}</p>

    <div v-if="!session.nostr.hasIdentity" class="settings-actions">
      <button class="btn btn-primary" @click="createIdentity">
        <span class="icon icon-key" /> {{ t('nostr.create') }}
      </button>
      <button class="btn btn-default" @click="showImport = !showImport">
        {{ t('nostr.insertExisting') }}
      </button>
    </div>

    <div v-else>
      <div class="settings-row">
        <label>{{ t('nostr.yourAddress') }}</label>
        <code class="identity-value">{{ session.nostr.npub }}</code>
        <button class="btn btn-default" :title="t('nostr.copy')" @click="copy(session.nostr.npub)">
          {{ t('nostr.copy') }}
        </button>
      </div>
      <div class="settings-actions">
        <button class="btn btn-default" @click="revealSecret">
          <span class="icon icon-lock-open" /> {{ t('nostr.showSecret') }}
        </button>
        <button class="btn btn-default" @click="showImport = !showImport">
          {{ t('nostr.insertOther') }}
        </button>
      </div>
    </div>

    <div v-if="secretShown" class="secret-warning">
      <strong>{{ t('nostr.secretTitle') }}</strong>
      <code class="identity-value">{{ secretShown }}</code>
      <div class="settings-actions">
        <button class="btn btn-default" @click="copy(secretShown)">{{ t('nostr.copy') }}</button>
        <button class="btn btn-default" @click="secretShown = ''">{{ t('nostr.hide') }}</button>
      </div>
      <p class="settings-note">{{ t('nostr.secretWarning') }}</p>
    </div>

    <div v-if="showImport" class="import-block">
      <p class="settings-note">{{ t('nostr.importNote') }}</p>
      <textarea v-model="secretInput" rows="2" placeholder="nsec1…" class="settings-secret-input" />
      <div class="settings-actions">
        <button class="btn btn-primary" :disabled="importing" @click="doImport">
          {{ importing ? t('nostr.importing') : t('nostr.import') }}
        </button>
      </div>
    </div>
  </section>
</template>
