<script lang="ts">
  import { statusText, tr } from "$lib/language";
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import { exchange, pairDevices, sync, toggleAuto, tryAddress, unlink } from "$lib/sync.svelte";
  import { qrPath, readInvitation } from "$lib/qr";
  import PairScanner from "./PairScanner.svelte";
  import DraftChoice from "./DraftChoice.svelte";
  import Toggle from "./Toggle.svelte";

  let address = $state("");
  let editing = $state(false);
  let replacement = $state("");
  let invitation = $state("");
  let show = $state(false);
  let host = $state(!window.RustyBoltSystem);
  let allowed = $state(window.RustyBoltSystem?.networkAllowed() ?? true);
  onMount(() => {
    function refresh() {
      allowed = window.RustyBoltSystem?.networkAllowed() ?? true;
      if (allowed && !address) {
        invoke<string | null>("lan_address").then((value) => address = value ?? "").catch(() => {});
      }
    }
    refresh();
    window.addEventListener("rusty-network", refresh);
    window.addEventListener("focus", refresh);
    return () => {
      window.removeEventListener("rusty-network", refresh);
      window.removeEventListener("focus", refresh);
    };
  });

  const parsed = $derived(readInvitation(invitation));

  function join() {
    if (!parsed) return;
    pairDevices(false, parsed.ip, parsed.secret);
    invitation = "";
  }
</script>

<div class="panel">
  <strong>{tr("По домашней сети", "Local network")}</strong>
  {#if !allowed}
    <p>{tr("Для связи с компьютером разреши доступ к локальной сети. Если окно запроса больше не появляется, открой разрешения Rusty Bolt в настройках Android. Ручной перенос ниже доступен без разрешения.", "Allow local network access to connect to your computer. If the prompt no longer appears, check Rusty Bolt’s permissions in Android settings. Manual transfer below works without this permission.")}</p>
    <button class="primary" onclick={() => window.RustyBoltSystem?.requestNetwork()}>{tr("Разрешить доступ к локальной сети", "Allow local network access")}</button>
    {#if sync.pair}<button onclick={() => void unlink()}>{tr("Забыть устройство", "Forget device")}</button>{/if}
  {:else if !sync.pair}
    <p>{tr("Открой Rusty Bolt на двух устройствах в одной сети Wi-Fi. Создай код на компьютере и отсканируй его телефоном.", "Open Rusty Bolt on both devices using the same Wi-Fi network. Create a code on your computer and scan it with your phone.")}</p>
    {#if host}
      <label>{tr("Локальный адрес ПК", "Computer’s local IP address")}
        <input bind:value={address} placeholder="192.168.1.10" autocomplete="off" />
      </label>
      <button class="primary" disabled={sync.busy || !address} onclick={() => pairDevices(true, address)}>{tr("Создать код подключения", "Create pairing code")}</button>
    {:else}
      <PairScanner onread={(text) => invitation = text} />
      <p>{tr("Можно также отсканировать QR обычной камерой и вставить распознанный текст. Перед подключением сверь адрес ПК.", "You can also scan the QR code with your camera app and paste the text here. Check the computer’s address before connecting.")}</p>
      <label>{tr("Код с компьютера", "Code from your computer")}
        <input type="password" bind:value={invitation} placeholder={tr("Адрес и код через /", "Address/code")} autocapitalize="off" autocomplete="off" spellcheck="false" />
      </label>
      {#if invitation && !parsed}<p role="status">{tr("Нужен полный код подключения с экрана ПК.", "Enter the entire pairing code shown on the computer.")}</p>{/if}
      <button class="primary" disabled={sync.busy || !parsed} onclick={join}>{parsed ? tr(`Подключиться к ${parsed.ip}`, `Connect to ${parsed.ip}`) : tr("Подключиться", "Connect")}</button>
    {/if}
    <button onclick={() => { host = !host; sync.message = ""; }}>{host ? tr("Ввести код другого устройства", "Enter a code from another device") : tr("Создать код здесь", "Create a code here")}</button>
  {:else}
    {@const pair = sync.pair}
    <p>{pair.host ? tr("Этот компьютер", "This computer") : tr("Подключение к ПК", "Connecting to")} · {pair.host ? sync.listening || pair.address : pair.address}</p>
    {#if pair.host && !pair.last}
      <p>{tr("Передай код только на своё устройство. Он содержит постоянный ключ доступа к прогрессу пары.", "Only share this code with your own device. It contains a permanent key that gives access to the pair’s progress.")}</p>
      <button onclick={() => show = !show}>{show ? tr("Скрыть код", "Hide code") : tr("Показать код подключения", "Show pairing code")}</button>
      {#if show}
        <svg class="qr" viewBox="-4 -4 37 37" role="img" aria-label={tr("QR-код подключения", "Pairing QR code")} shape-rendering="crispEdges">
          <path fill="black" d={qrPath("RB1 " + pair.address + "/" + pair.secret)} />
        </svg>
        <code>{pair.address}/{pair.secret}</code>
      {/if}
    {/if}
    {#if pair.last}
      {#if sync.candidate}
        <p>{tr("Проверяем адрес", "Trying address")} · {sync.candidate}</p>
        <button disabled={sync.sending} onclick={() => tryAddress("")}>{tr("Вернуть автопоиск", "Use automatic discovery")}</button>
      {/if}
      <p>{tr("Последний приём данных", "Last received")} · {new Date(pair.last).toLocaleString(tr("ru-RU", "en-US"))}</p>
    {/if}
    <div class="line">{tr("Автоматический обмен", "Automatic sync")} <Toggle label={tr("Автоматический обмен", "Automatic sync")} on={pair.auto} disabled={sync.sending} onflip={toggleAuto} /></div>
    <p>{tr("Передаются пройденные уроки, дни, достижения и черновики с кодом. Для обмена выйди из урока на обоих устройствах и оставь приложения открытыми.", "Sync includes completed lessons, study days, achievements and code drafts. Leave the lesson on both devices and keep both apps open.")}</p>
    {#if !pair.auto || !pair.host}
      <button class="primary" disabled={sync.busy} onclick={exchange}>{sync.busy ? tr("Подключение…", "Connecting…") : tr("Обменяться сейчас", "Sync now")}</button>
    {/if}
    {#if pair.last}
      {#if editing}
        <p>{tr("Если поиск в Wi-Fi заблокирован, введи адрес из настроек сети компьютера. Привязка сохранится. Адрес запомним после успешного обмена.", "If Wi-Fi blocks discovery, enter the IP address from your computer’s network settings. You’ll stay paired. The new address is saved after a successful sync.")}</p>
        <label>{tr("Локальный адрес ПК", "Computer’s local IP address")}
          <input bind:value={replacement} placeholder="192.168.1.10" autocomplete="off" />
        </label>
        <button disabled={sync.sending || (sync.busy && !(pair.host && pair.auto)) || !readInvitation(replacement.trim() + "/" + pair.secret)}
          onclick={() => { tryAddress(replacement); editing = false; }}>{tr("Проверить адрес", "Try address")}</button>
        <button onclick={() => editing = false}>{tr("Отмена", "Cancel")}</button>
      {:else}
        <button onclick={() => { replacement = pair.host ? address || pair.address : pair.address; editing = true; }}>{tr("Изменить адрес ПК", "Change computer address")}</button>
      {/if}
    {/if}
    <button disabled={sync.sending} onclick={() => { show = editing = false; void unlink(); }}>{pair.last ? tr("Забыть устройство", "Forget device") : tr("Отменить подключение", "Cancel pairing")}</button>
  {/if}
  {#if sync.message}<p role="status">{statusText(sync.message)}</p>{/if}
  {#if sync.conflicts.length}
    <strong>{tr("Разные черновики", "Different drafts")} · {sync.conflicts.length}</strong>
    <p>{tr("Пока ты выбираешь, у каждого устройства остаётся свой вариант. Пройденные уроки и достижения сохранятся при любом выборе.", "Each device keeps its own draft until you choose. Completed lessons and achievements stay with you either way.")}</p>
    {#each sync.conflicts as conflict (conflict.id)}
      {#key JSON.stringify([conflict.local?.version, conflict.remote?.version, conflict.reason])}
        <DraftChoice {conflict} />
      {/key}
    {/each}
  {/if}
</div>

<style>
  .qr { background: white; width: min(100%, 16rem); aspect-ratio: 1; justify-self: center; }
  .panel { display: grid; grid-template-columns: minmax(0, 1fr); gap: .7rem; margin-block: .75rem; background: var(--panel); padding: 1rem; border: 1px solid var(--line); border-radius: 1rem; }
  p { color: var(--muted); font-size: .85rem; margin: 0; }
  code { display: block; min-width: 0; overflow-wrap: anywhere; user-select: all; -webkit-user-select: all; font: .9rem/1.6 var(--mono); }
  label, .line { font-size: .9rem; font-weight: 600; }
  .line { display: flex; justify-content: space-between; align-items: center; gap: .6rem; }
  input, button { width: 100%; min-width: 0; padding: .6rem; border: 1px solid var(--line); border-radius: .65rem; background: var(--bg); color: var(--text); font: inherit; box-sizing: border-box; }
  input { font: .85rem var(--mono); margin-top: .35rem; }
  button { cursor: pointer; font-size: .875rem; font-weight: 700; }
  button.primary { background: var(--accent); color: var(--on-accent); border-color: var(--accent); }
  button:disabled { opacity: .6; cursor: default; }
</style>
