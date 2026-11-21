<script setup>
import coffee from '../assets/icons/coffee.png'
import monero from '../assets/icons/monero.png'
import pirate from '../assets/icons/pirate.png'
import { session } from '../stores/session.js'
</script>

<template>
  <div class="toolbar toolbar-footer statusbar">
    <div class="statusbar-left">
      <template v-if="session.transport === 'nostr'">
        <span
          class="status-dot"
          :class="session.nostr.hasIdentity && session.relays.length ? 'online' : 'offline'"
        />
        <span class="status-text">
          Nostr
          <template v-if="!session.nostr.hasIdentity"> · keine Identität</template>
          <template v-else-if="!session.relays.length"> · kein Relais</template>
          <template v-else> · {{ session.relays.length }} Relais</template>
        </span>
      </template>
      <template v-else>
        <span
          class="status-dot"
          :class="session.connection.connected ? 'online' : 'offline'"
        />
        <span class="status-text">
          {{ session.connection.connected
            ? (session.connection.tls ? 'Verbunden über TLS' : 'Verbunden')
            : 'Nicht verbunden' }}
        </span>
      </template>
      <span v-if="session.busy" class="status-text muted"> · arbeitet …</span>
      <span v-if="session.status" class="status-text ok"> · {{ session.status }}</span>
      <span v-if="session.error" class="status-text error"> · {{ session.error }}</span>
    </div>
  </div>
</template>
