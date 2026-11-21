<script setup>
import { session, openView } from '../../../stores/session.js'

const views = [
  { id: 'home', icon: 'icon-home', title: 'Home' },
  { id: 'groups', icon: 'icon-chat', title: 'Gruppen' },
  { id: 'contacts', icon: 'icon-users', title: 'Kontakte' },
  { id: 'settings', icon: 'icon-cog', title: 'Einstellungen' },
]
</script>

<template>

    <div class="verticalmenu">
      <button
        v-for="view in views"
        :key="view.id"
        type="button"
        class="btn btn-vertical btn-default"
        :class="{ active: session.view === view.id }"
        :title="view.title"
        @click="openView(view.id)"
      >
        <span class="icon" :class="view.icon" />
      </button>
    </div>

</template>

<style scoped>

.verticalmenu {
    display: flex;
    flex-direction: column;
    width:30px;
    min-height: 100%;
    justify-content:space-between;
}

.btn-vertical {
    width: 100%;
    height: calc((100vh - 52px)/ 4);
    border-radius: 0px;
}

</style>