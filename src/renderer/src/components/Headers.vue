<script setup>
  import Quickmenu from './subs/headers/Quickmenu.vue';
  import Center from './subs/headers/CenterContent.vue';

  const emit = defineEmits(['setView']);

  function onSetView(view) {
    emit('setView', view);
  }
</script>

<template>
  <div class="toolbar toolbar-header">
    <div class="toolbar-actions">
      <div class="pane-group">
        <Quickmenu @setView="onSetView" />
        <Center />
      </div>
    </div>
  </div>
</template>
