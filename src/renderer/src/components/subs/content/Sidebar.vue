<script setup>
import Contacts from './sidebars/Contacts.vue'
import Dms from './sidebars/Dms.vue'
import Groups from './sidebars/Groups.vue'
import SettingsNav from './sidebars/SettingsNav.vue'
import { session } from '../../../stores/session.js'
</script>

<template>
  <Groups v-if="session.view === 'directory'" />
  <Contacts v-else-if="session.view === 'contacts'" />
  <Dms v-else-if="session.view === 'dm'" />
  <SettingsNav v-else-if="session.view === 'settings'" />
  <Groups v-else />
</template>
