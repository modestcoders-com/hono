<script setup>
import HomePage from './main/HomePage.vue'
import DirectoryPage from './main/DirectoryPage.vue'
import ContactPage from './main/ContactPage.vue'
import Chats from './main/Chats.vue'
import PostInput from './main/PostInput.vue'
import Settings from './main/Settings.vue'
import { t } from '../../../i18n/index.js'
import { activeChannel, session } from '../../../stores/session.js'
</script>

<template>
  <Settings v-if="session.view === 'settings'" />
  <DirectoryPage v-else-if="session.view === 'directory'" />
  <ContactPage v-else-if="session.view === 'contacts'" />
  <HomePage v-else-if="session.view === 'home'" />
  <div v-else-if="session.view === 'dm'" class="content-wrap">
    <template v-if="activeChannel && activeChannel.scope === 'dm'">
      <div class="content-scroll">
        <Chats />
      </div>
      <PostInput />
    </template>
    <div v-else class="chats-empty">
      <p class="icon icon-mail big-icon" />
      <strong>{{ t('dms.noSelection') }}</strong>
      <p>{{ t('dms.noSelectionText') }}</p>
    </div>
  </div>
  <div v-else class="content-wrap">
    <div class="content-scroll">
      <Chats />
    </div>
    <PostInput />
  </div>
</template>
