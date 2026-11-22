<script setup>
import { computed, onMounted, ref } from 'vue'
import { getDB } from '../../../../db/provider.js'
import { errorText } from '../../../../services/api.js'
import { t } from '../../../../i18n/index.js'
import {
  connect,
  disconnect,
  fail,
  notify,
  session,
} from '../../../../stores/session.js'

// Kostenlose Anbieter. Es wird nur eingetragen, was ohne Zugang geprüft werden
// kann – die Registrierung selbst findet auf der jeweiligen Website statt.
const PROVIDERS = [
  {
    id: 'eternal',
    labelKey: 'usenet.providerEternal',
    host: 'news.eternal-september.org',
    port: 563,
    tls_mode: 'implicit',
    hintKey: 'usenet.hintEternal',
  },
  {
    id: 'mixmin',
    labelKey: 'usenet.providerMixmin',
    host: 'news.mixmin.net',
    port: 563,
    tls_mode: 'implicit',
    hintKey: 'usenet.hintMixmin',
  },
  { id: 'custom', labelKey: 'usenet.providerCustom', host: '', port: 563, tls_mode: 'implicit', hintKey: '' },
]

const account = ref({
  host: '',
  port: 563,
  tls_mode: 'implicit',
  username: '',
  password: '',
})
const hasPassword = ref(false)
const savingServer = ref(false)
const selectedProvider = ref('custom')

const provider = computed(
  () => PROVIDERS.find(entry => entry.id === selectedProvider.value) || PROVIDERS[2],
)

onMounted(async () => {
  const db = await getDB()
  const server = await db.getServer()
  if (!server) return

  account.value.host = server.host
  account.value.port = server.port
  account.value.tls_mode = server.tls_mode
  account.value.username = server.username || ''
  hasPassword.value = server.has_password

  const match = PROVIDERS.find(entry => entry.host && entry.host === server.host)
  selectedProvider.value = match ? match.id : 'custom'
})

function chooseProvider() {
  const entry = provider.value
  if (!entry.host) {
    account.value.host = ''
    account.value.port = 563
    account.value.tls_mode = 'implicit'
    return
  }
  account.value.host = entry.host
  account.value.port = entry.port
  account.value.tls_mode = entry.tls_mode
}

function onTlsChange() {
  if (account.value.tls_mode === 'implicit' && Number(account.value.port) === 119) {
    account.value.port = 563
  } else if (account.value.tls_mode === 'starttls' && Number(account.value.port) === 563) {
    account.value.port = 119
  }
}

async function saveServer() {
  if (!account.value.host.trim()) {
    fail(t('usenet.needServer'))
    return false
  }

  savingServer.value = true
  try {
    const db = await getDB()
    await db.saveServer({
      host: account.value.host.trim(),
      port: Number(account.value.port) || 563,
      tls_mode: account.value.tls_mode,
      username: account.value.username.trim() || null,
      password: account.value.password || null,
    })
    session.server = await db.getServer()
    hasPassword.value = !!session.server?.has_password
    account.value.password = ''
    notify(t('usenet.saved'))
    return true
  } catch (error) {
    fail(errorText(error))
    return false
  } finally {
    savingServer.value = false
  }
}

async function testConnection() {
  if (!(await saveServer())) return
  await disconnect()
  await connect()
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('usenet.title') }}</h4>
    <p class="settings-note">{{ t('usenet.note') }}</p>

    <div class="settings-row">
      <label for="provider">{{ t('usenet.provider') }}</label>
      <select id="provider" v-model="selectedProvider" @change="chooseProvider">
        <option v-for="entry in PROVIDERS" :key="entry.id" :value="entry.id">
          {{ t(entry.labelKey) }}
        </option>
      </select>
    </div>
    <p v-if="provider.hintKey" class="settings-provider-note">{{ t(provider.hintKey) }}</p>

    <div class="settings-row">
      <label for="host">{{ t('usenet.server') }}</label>
      <input id="host" v-model="account.host" type="text" :placeholder="t('usenet.hostPlaceholder')" />
    </div>

    <div class="settings-row">
      <label for="port">{{ t('usenet.port') }}</label>
      <input id="port" v-model="account.port" type="number" min="1" max="65535" />
    </div>

    <div class="settings-row">
      <label for="tls">{{ t('usenet.encryption') }}</label>
      <select id="tls" v-model="account.tls_mode" @change="onTlsChange">
        <option value="implicit">{{ t('usenet.tlsImplicit') }}</option>
        <option value="starttls">{{ t('usenet.tlsStarttls') }}</option>
        <option value="none">{{ t('usenet.tlsNone') }}</option>
      </select>
    </div>

    <div class="settings-row">
      <label for="username">{{ t('usenet.username') }}</label>
      <input id="username" v-model="account.username" type="text" autocomplete="username" />
    </div>

    <div class="settings-row">
      <label for="password">{{ t('usenet.password') }}</label>
      <input
        id="password"
        v-model="account.password"
        type="password"
        autocomplete="current-password"
        :placeholder="hasPassword ? t('usenet.passwordStored') : ''"
      />
    </div>

    <div class="settings-actions">
      <button class="btn btn-default" :disabled="savingServer" @click="saveServer">
        {{ t('usenet.save') }}
      </button>
      <button class="btn btn-primary" :disabled="savingServer || session.busy" @click="testConnection">
        <span class="icon icon-network" />
        {{ session.connection.connected ? t('usenet.reconnect') : t('usenet.test') }}
      </button>
      <button
        v-if="session.connection.connected"
        class="btn btn-default"
        :disabled="session.busy"
        @click="disconnect()"
      >
        {{ t('usenet.disconnect') }}
      </button>
    </div>

    <p v-if="session.connection.connected" class="settings-status ok">
      <span class="status-dot online" />
      {{ session.connection.tls ? t('usenet.connectedTls') : t('usenet.connected') }}
      <span v-if="session.connection.greeting"> · {{ session.connection.greeting }}</span>
      <span v-if="!session.connection.can_post"> · {{ t('usenet.postingDisabled') }}</span>
    </p>
    <p v-else class="settings-status">{{ t('usenet.disconnected') }}</p>
  </section>
</template>
