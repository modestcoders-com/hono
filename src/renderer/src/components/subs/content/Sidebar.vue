<script setup>
  import Contacts from './sidebars/Contacts.vue';
  import Profile from './sidebars/Profile.vue';
  import Groups from './sidebars/Groups.vue';

  const props = defineProps({
    activeView: { type: String, default: 'profile' }
  });
</script>

<template>
    <Profile v-if="activeView === 'profile' || activeView === 'home'" />
    <Contacts v-if="activeView === 'contacts'" />
    <Groups v-if="activeView === 'groups'" />
</template>
