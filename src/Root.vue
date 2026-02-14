<script setup lang="ts">
import { darkTheme } from "naive-ui";
import App from "./App.vue";
</script>

<template>
  <n-config-provider :theme="darkTheme">
    <App />
    <n-global-style />
  </n-config-provider>
</template>

<style scoped></style>
