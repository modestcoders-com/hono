<script setup>
  import Tabs from "./Tabs.vue"
  import { ref } from 'vue';

  const emit = defineEmits(['setView']);
  const activeBtn = ref('home');

  function clickView(view) {
    activeBtn.value = view;
    emit('setView', view);
  }
</script>

<template>
    <div class="pane-sm">
      <div class="btn-group mx-1">
        <button type="button" class="btn btn-default me-1" :class="{ active: activeBtn === 'home' }" title="Settings" @click="clickView('home')"><span class="icon icon-home"></span></button>
        <button type="button" class="btn btn-default" :class="{ active: activeBtn === 'groups' }" title="Groups" @click="clickView('groups')"><span class="icon icon-chat"></span></button>
        <button type="button" class="btn btn-default" :class="{ active: activeBtn === 'contacts' }" title="Chats" @click="clickView('contacts')"><span class="icon icon-comment"></span></button>
        <button type="button" class="btn btn-default ms-1" :class="{ active: activeBtn === 'settings' }" title="Settings" @click="clickView('settings')"><span class="icon icon-cog"></span></button>
      </div>
    </div>
    <div class="pane w-100">
      <Tabs />
    </div>
</template>

