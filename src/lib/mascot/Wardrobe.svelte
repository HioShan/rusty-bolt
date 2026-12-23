<script lang="ts">
  import { tr, awardText, hatName } from "$lib/language";
  import { settings, setSetting } from "$lib/settings.svelte";
  import { progress } from "$lib/progress.svelte";
  import { react } from "$lib/shell/shell.svelte";
  import { wardrobe, canWear, festiveHat, type Outfit } from "./calendar";
  import Mascot from "./Mascot.svelte";

  const awards = $derived(progress.view.achievements);
  const selected = $derived(canWear(settings.outfit, awards) ? settings.outfit : "none");
  const count = $derived(wardrobe.filter((item) => item.need && canWear(item.id, awards)).length);

  function choose(id: Outfit) {
    setSetting("outfit", id);
    react("wink");
  }
</script>

<div class="wardrobe">
  <strong>{tr("Гардероб", "Wardrobe")} · {count} {tr("из", "of")} {wardrobe.length - 1}</strong>
  <p>{tr("Открывай новые образы за достижения. Выбор сохраняется на этом устройстве.", "Earn achievements to unlock hats. Your choice is saved on this device.")}</p>
  {#if settings.festive && $festiveHat !== "none"}
    <p>{tr(`Сегодня на Rusty «${hatName($festiveHat)}». После праздника вернётся выбранный образ.`, `Rusty is wearing the ${hatName($festiveHat)} hat today. Your selection will return after the holiday.`)}</p>
  {/if}
  <div class="grid">
    {#each wardrobe as item (item.id)}
      {@const award = awards.find((a) => a.id === item.need)}
      {@const unlocked = canWear(item.id, awards)}
      <button type="button" disabled={!unlocked} aria-pressed={selected === item.id} onclick={() => choose(item.id)}>
        <span class="portrait" aria-hidden="true"><Mascot hat={item.id} rust={1} size={88} animated={false} /></span>
        <strong>{hatName(item.id)}</strong>
        <small>{unlocked ? selected === item.id ? tr("Выбрано", "Selected") : tr("Надеть", "Wear") : award ? awardText(award).about : tr("За достижение", "Unlock with an achievement")}</small>
      </button>
    {/each}
  </div>
</div>

<style>
  .wardrobe { padding: .8rem 0 1rem; border-bottom: 1px solid var(--line); }
  p, small { color: var(--muted); font-size: .8rem; line-height: 1.4; }
  p { margin: .35rem 0 .75rem; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(7.7rem, 100%), 1fr)); gap: .5rem; }
  button {
    display: flex; flex-direction: column; align-items: center; gap: .3rem;
    font: inherit; font-size: .85rem; background: var(--panel); color: var(--text);
    border: 1px solid var(--line); border-radius: .85rem; padding: .6rem .4rem; cursor: pointer;
  }
  .portrait { height: 58px; padding-top: 3px; overflow: hidden; }
  button[aria-pressed="true"] { border-color: var(--accent); box-shadow: inset 0 0 0 1px var(--accent); background: var(--accent-soft); }
  button:disabled { cursor: default; }
  button:disabled .portrait { filter: grayscale(.85); opacity: .7; }
  button:not(:disabled):hover { border-color: var(--accent); }
</style>
