<script setup>
import { login } from './spotify'
</script>

<template>
  <main class="main-page">
    <div class="containers">
      <!-- <div id="login-page"> -->
        <!-- <button id="login-btn" @click="login"> -->
          <!-- <img src="./assets/Spotify_logo_without_text.svg.png" alt="Spotify Logo"> -->
          <!-- Connect Spotify</button> -->
      <!-- </div> -->
       <div class="iPod">
          <div id="screen"></div> 
          <img id="iPod-Body" src="./assets/iPodBody.png">
          <img id="iPod-Outer" src="./assets/iPodOuterCircle.png">
          <img id="iPod-Inner" src="./assets/iPodButton.png">
          <img id="iPod-Menu" src="./assets/iPodMenu.png">

       </div>  
    </div>
  </main>
</template>



<style src="./styles.css"></style>