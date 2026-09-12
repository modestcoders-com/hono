<script setup>
  import Sidebar from "./subs/content/Sidebar.vue"
  import Content from "./subs/content/Content.vue"
  import Settings from "./subs/content/main/Settings.vue"

  const props = defineProps({
    activeView: { type: String, default: 'profile' }
  });

  const emit = defineEmits(['contactClick']);

  console.log('🔵 Main.vue activeView:', props.activeView);

  function onContactClick(contact) {
    emit('contactClick', contact);
  }
</script>

<template>
  <div class="window">
    <div class="window-content">
      <div v-if="activeView === 'settings'" class="pane">
        <Settings />
      </div>
      <div v-else class="pane-group">
        <div class="pane-sm sidebar">
          <Sidebar :activeView="activeView" />               
        </div>
        <div class="pane">
          <Content @contactClick="onContactClick" />
        </div>
      </div>
    </div>
  </div>
</template>
