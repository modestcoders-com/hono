<script setup>
  import { ref } from 'vue';

  const name = ref('hono User');
  const mail = ref('user@hono.local');

  function changeData() {
    alert('Profile Settings – coming soon!');
  }
</script>

<template>
    <div>
        <ul class="list-group">
            <li class="list-group-item d-flex flex-column justify-content-center">
                <img class="img-circle media-object pull-left" src="../../../../assets/avatar/avatar.png" width="128" height="128" />
            </li>
            <li class="list-group-item">
                <div class="media-body d-flex flex-column">
                    <strong>my Profile</strong>
                    <div class="justify-content-around">
                        <p>Name: </p><p>{{ name }}</p>
                    </div>
                    <div class="justify-content-around">
                        <p>Mail: </p><p>{{ mail }}</p>
                    </div>
                </div>
            </li>
        </ul>
        <button type="button" class="btn btn-default w-100" @click="changeData()"><span class="icon icon-cog"></span>change settings</button>
    </div>
</template>
