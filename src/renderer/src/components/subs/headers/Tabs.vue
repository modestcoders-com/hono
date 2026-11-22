<script setup>
import { t } from '../../../i18n/index.js'
import { openView, selectChannel, session, unsubscribe } from '../../../stores/session.js'

function close(event, channel) {
  event.stopPropagation()
  unsubscribe(channel.id)
}
</script>

<template>
  <div class="pane tabs-pane">
    <div class="tab-group">
      <div
        v-for="channel in session.channels"
        :key="channel.id"
        class="tab-item"
        :class="{ active: session.activeChannelId === channel.id }"
        :title="channel.name"
        @click="selectChannel(channel.id)"
      >
        <span class="tab-label">{{ channel.display_name }}</span>
        <span
          class="icon icon-cancel icon-close-tab"
          title="Gruppe abbestellen"
          @click="close($event, channel)"
        />
      </div>

      <div v-if="session.channels.length === 0" class="tab-item tab-item-fixed tab-empty">
        Keine Gruppe abonniert
      </div>

      <div class="tab-item tab-item-fixed" :title="t('groups.newGroup')" @click="openView('groups')">
        <span class="icon icon-plus" />
      </div>
    </div>
  </div>
</template>
