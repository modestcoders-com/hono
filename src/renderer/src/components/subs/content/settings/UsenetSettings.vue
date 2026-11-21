<script setup>
import { computed, onMounted, ref } from 'vue'
import { getDB } from '../../../../db/provider.js'
import { errorText } from '../../../../services/api.js'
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
    label: 'Eternal September (kostenlos)',
    host: 'news.eternal-september.org',
    port: 563,
    tls_mode: 'implicit',
    hint: 'Kostenlos, Registrierung unter https://www.eternal-september.org/RegisterNewsAccount.php',
  },
  {
    id: 'mixmin',
    label: 'Mixmin (kostenlos)',
    host: 'news.mixmin.net',
    port: 563,
    tls_mode: 'implicit',
    hint: 'Kostenlos, Registrierung über die Website von Mixmin. Neue Konten werden nicht durchgehend angenommen.',
  },
  { id: 'custom', label: 'Eigener Anbieter', host: '', port: 563, tls_mode: 'implicit', hint: '' },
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
    fail('Bitte einen Server angeben')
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
    notify('Server-Einstellungen gespeichert')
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
    <h4>Usenet-Server</h4>
    <p class="settings-note">
      Zugangsdaten liegen ausschließlich lokal in der SQLite-Datenbank.
    </p>

    <div class="settings-row">
      <label for="provider">Anbieter</label>
      <select id="provider" v-model="selectedProvider" @change="chooseProvider">
        <option v-for="entry in PROVIDERS" :key="entry.id" :value="entry.id">
          {{ entry.label }}
        </option>
      </select>
    </div>
    <p v-if="provider.hint" class="settings-provider-note">{{ provider.hint }}</p>

    <div class="settings-row">
      <label for="host">Server</label>
      <input id="host" v-model="account.host" type="text" placeholder="news.example.org" />
    </div>

    <div class="settings-row">
      <label for="port">Port</label>
      <input id="port" v-model="account.port" type="number" min="1" max="65535" />
    </div>

    <div class="settings-row">
      <label for="tls">Verschlüsselung</label>
      <select id="tls" v-model="account.tls_mode" @change="onTlsChange">
        <option value="implicit">TLS direkt (Port 563 / 443)</option>
        <option value="starttls">STARTTLS (Port 119)</option>
        <option value="none">Unverschlüsselt (nur zum Testen)</option>
      </select>
    </div>

    <div class="settings-row">
      <label for="username">Benutzer</label>
      <input id="username" v-model="account.username" type="text" autocomplete="username" />
    </div>

    <div class="settings-row">
      <label for="password">Passwort</label>
      <input
        id="password"
        v-model="account.password"
        type="password"
        autocomplete="current-password"
        :placeholder="hasPassword ? '•••••••• (gespeichert)' : ''"
      />
    </div>

    <div class="settings-actions">
      <button class="btn btn-default" :disabled="savingServer" @click="saveServer">
        Speichern
      </button>
      <button class="btn btn-primary" :disabled="savingServer || session.busy" @click="testConnection">
        <span class="icon icon-network" />
        {{ session.connection.connected ? 'Neu verbinden' : 'Verbindung testen' }}
      </button>
      <button
        v-if="session.connection.connected"
        class="btn btn-default"
        :disabled="session.busy"
        @click="disconnect()"
      >
        Trennen
      </button>
    </div>

    <p v-if="session.connection.connected" class="settings-status ok">
      <span class="status-dot online" />
      Verbunden{{ session.connection.tls ? ' über TLS' : '' }}
      <span v-if="session.connection.greeting"> · {{ session.connection.greeting }}</span>
      <span v-if="!session.connection.can_post"> · Posten nicht erlaubt</span>
    </p>
    <p v-else class="settings-status">Nicht verbunden.</p>
  </section>
</template>
