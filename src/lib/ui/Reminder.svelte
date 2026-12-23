<script lang="ts">
  import { onMount } from "svelte";
  import { tr } from "$lib/language";
  import Toggle from "./Toggle.svelte";

  const phone = window.RustyBoltSystem;
  const initial = phone?.reminderMinute() ?? -1;
  let minute = $state(initial);
  let chosen = $state(initial < 0 ? 1140 : initial);
  let denied = $state(initial >= 0 && !phone?.notificationsAllowed());
  const clock = $derived([Math.floor(chosen / 60), chosen % 60].map(n => String(n).padStart(2, "0")).join(":"));

  function refresh() {
    minute = phone?.reminderMinute() ?? -1;
    denied = !phone?.notificationsAllowed();
  }
  onMount(() => {
    window.addEventListener("rusty-reminder", refresh);
    return () => window.removeEventListener("rusty-reminder", refresh);
  });
  function change(time: string) {
    if (!time) return;
    const [hour, min] = time.split(":").map(Number);
    chosen = hour * 60 + min;
    if (minute >= 0) phone?.setReminder(chosen);
  }
</script>

{#if phone}
  <section>
    <div>
      <strong>{tr("Напоминать каждый день", "Daily study reminder")}</strong>
      <Toggle label={tr("Напоминать каждый день", "Daily study reminder")} on={minute >= 0}
        onflip={() => phone?.setReminder(minute >= 0 ? -1 : chosen)} />
    </div>
    <label>{tr("Местное время", "Local time")}
      <input type="time" value={clock} required onchange={event => change(event.currentTarget.value)} />
    </label>
    <small>{tr("Уведомление приходит на этот телефон без интернета. Android может немного задержать его.", "Reminders work offline on this phone. Android may delay delivery slightly.")}</small>
    {#if denied}
      <small role="status">{tr("Разреши уведомления Rusty Bolt в настройках Android.", "Allow Rusty Bolt notifications in Android settings.")}</small>
    {/if}
  </section>
{/if}

<style>
  section { display: grid; gap: .65rem; margin-block: 1rem; }
  div, label { display: flex; align-items: center; justify-content: space-between; gap: .5rem; }
  input { font: inherit; color: inherit; border: 1px solid var(--line); background: var(--panel); padding: .5rem; border-radius: .7rem; }
  small { color: var(--muted); }
</style>
