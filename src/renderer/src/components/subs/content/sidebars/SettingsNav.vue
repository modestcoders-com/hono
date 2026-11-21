<script setup>
import TransportSwitch from '../settings/TransportSwitch.vue'
import { session } from '../../../../stores/session.js'

const tabs = [
  { id: 'nostr', label: 'Nostr', icon: 'icon-network', transport: 'nostr' },
  { id: 'usenet', label: 'Usenet', icon: 'icon-newspaper', transport: 'usenet' },
  { id: 'profile', label: 'Profil', icon: 'icon-user' },
  { id: 'appearance', label: 'Darstellung', icon: 'icon-adjust' },
]
</script>

<template>
  <div class="settings-nav">
    <TransportSwitch />

    <div class="side-heading">Einstellungen</div>
    <button
      v-for="tab in tabs"
      :key="tab.id"
      type="button"
      class="settings-nav-item"
      :class="{ active: session.settingsTab === tab.id }"
      @click="session.settingsTab = tab.id"
    >
      <span class="icon" :class="tab.icon" />
      <span>{{ tab.label }}</span>
      <span v-if="tab.transport && tab.transport === session.transport" class="nav-badge">
        aktiv
      </span>
    </button>
  </div>
</template>
