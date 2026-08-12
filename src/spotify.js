import { invoke } from '@tauri-apps/api/core'
//let greetInputEl;
//let greetMsgEl;
let loginSuccess = false;

//async function greet() {
  // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
  //greetMsgEl.textContent = await invoke("greet", { name: greetInputEl.value });
//}
const params = new URLSearchParams(window.location.search);
const code = params.get("code");

if (code) {
  const accessToken = await invoke("exchange_code", { code });

  const me = await invoke("get_me", {
    accessToken
  });

  console.log(me);
}

export async function login() {
  await invoke("spotify_login");
  console.log("Spotify Login Success")

  loginSuccess = true;
  return loginSuccess;
}