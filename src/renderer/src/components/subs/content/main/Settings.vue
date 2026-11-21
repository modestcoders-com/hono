<script setup>
import { session } from '../../../../stores/session.js'
import AppearanceSettings from '../settings/AppearanceSettings.vue'
import ProfileSettings from '../settings/ProfileSettings.vue'
import UsenetSettings from '../settings/UsenetSettings.vue'
import GroupFilterSettings from '../settings/GroupFilterSettings.vue'
import NostrIdentitySettings from '../settings/NostrIdentitySettings.vue'
import RelaySettings from '../settings/RelaySettings.vue'
</script>

<template>
  <div class="settings-content-scroll">
    <div v-show="session.settingsTab === 'nostr'">
      <NostrIdentitySettings />
      <RelaySettings />
    </div>

    <div v-show="session.settingsTab === 'usenet'">
      <UsenetSettings />
      <GroupFilterSettings />
    </div>

    <div v-show="session.settingsTab === 'profile'">
      <ProfileSettings />
    </div>

    <div v-show="session.settingsTab === 'appearance'">
      <AppearanceSettings />
    </div>
  </div>
</template>
