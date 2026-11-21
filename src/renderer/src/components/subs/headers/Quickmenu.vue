<script setup>
import { session, openView } from '../../../stores/session.js'

const views = [
  { id: 'home', icon: 'icon-home', title: 'Profil' },
  { id: 'groups', icon: 'icon-chat', title: 'Gruppen' },
  { id: 'contacts', icon: 'icon-users', title: 'Kontakte' },
  { id: 'settings', icon: 'icon-cog', title: 'Einstellungen' },
]
</script>

<template>
  <div class="pane-sm">
    <div class="btn-group quickmenu">
      <button
        v-for="view in views"
        :key="view.id"
        type="button"
        class="btn btn-default"
        :class="{ active: session.view === view.id }"
        :title="view.title"
        @click="openView(view.id)"
      >
        <span class="icon" :class="view.icon" />
      </button>
    </div>
  </div>
</template>
