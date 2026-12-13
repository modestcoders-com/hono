<script setup>
import HomeSidebar from './sidebars/HomeSidebar.vue'
import Contacts from './sidebars/Contacts.vue'
import Groups from './sidebars/Groups.vue'
import SettingsNav from './sidebars/SettingsNav.vue'
import { session } from '../../../stores/session.js'
</script>

<template>
  <HomeSidebar v-if="session.view === 'home'" />
  <Groups v-else-if="session.view === 'directory'" />
  <Contacts v-else-if="session.view === 'contacts' || session.view === 'dm'" />
  <SettingsNav v-else-if="session.view === 'settings'" />
  <Groups v-else />
</template>
