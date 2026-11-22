<script setup>
import TransportSwitch from '../settings/TransportSwitch.vue'
import { t } from '../../../../i18n/index.js'
import { session } from '../../../../stores/session.js'

const tabs = [
  { id: 'nostr', labelKey: 'transport.nostr', icon: 'icon-network', transport: 'nostr' },
  { id: 'usenet', labelKey: 'transport.usenet', icon: 'icon-newspaper', transport: 'usenet' },
  { id: 'profile', labelKey: 'profile.title', icon: 'icon-user' },
  { id: 'appearance', labelKey: 'appearance.title', icon: 'icon-adjust' },
]
</script>

<template>
  <div class="settings-nav">
    <TransportSwitch />

    <div class="side-heading">{{ t('settings.heading') }}</div>
    <button
      v-for="tab in tabs"
      :key="tab.id"
      type="button"
      class="settings-nav-item"
      :class="{ active: session.settingsTab === tab.id }"
      @click="session.settingsTab = tab.id"
    >
      <span class="icon" :class="tab.icon" />
      <span>{{ t(tab.labelKey) }}</span>
      <span v-if="tab.transport && tab.transport === session.transport" class="nav-badge">
        {{ t('settings.active') }}
      </span>
    </button>
  </div>
</template>
