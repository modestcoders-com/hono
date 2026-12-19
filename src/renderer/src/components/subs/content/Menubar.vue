<script setup>
import { t } from '../../../i18n/index.js'
import { session, openView } from '../../../stores/session.js'

const views = [
  { id: 'home', icon: 'icon-home', key: 'nav.home' },
  { id: 'contacts', icon: 'icon-user', key: 'nav.contacts' },
  { id: 'dm', icon: 'icon-mail', key: 'nav.dms' },
  { id: 'groups', icon: 'icon-chat', key: 'nav.groups' },
  { id: 'settings', icon: 'icon-cog', key: 'nav.settings' },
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
        :title="t(view.key)"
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
    height: calc((100vh - 52px)/ 5);
    border-radius: 0px;
}

</style>