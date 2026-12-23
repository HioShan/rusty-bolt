<script lang="ts">
  // Выключатель: «да» или «нет».
  //
  // Пример:  <Toggle label="Автоотступ" on={settings.autoIndent} onflip={() => ...} />

  interface Props {
    /** Подпись для программ чтения с экрана. */
    label: string;
    on: boolean;
    /** Что сделать, когда выключатель нажали. */
    onflip: () => void;
    disabled?: boolean;
  }

  let { label, on, onflip, disabled = false }: Props = $props();
</script>

<button type="button" class="toggle" class:on role="switch" aria-checked={on} aria-label={label} {disabled} onclick={onflip}><span></span></button>

<style>
  .toggle {
    flex: none;
    box-sizing: border-box;
    width: 3.125rem;
    height: 1.875rem;
    padding: 0.1875rem;
    border: none;
    border-radius: 0.9375rem;
    background-color: var(--line);
    cursor: pointer;
    transition: background-color 160ms;
  }

  .toggle span {
    display: block;
    width: 1.5rem;
    height: 1.5rem;
    border-radius: 50%;
    background-color: var(--bg);
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.25);
    transition: transform 160ms;
  }

  .toggle.on {
    background-color: var(--accent);
  }

  .toggle.on span {
    transform: translateX(1.25rem);
  }

  .toggle:disabled {
    cursor: default;
    opacity: 0.6;
  }
</style>
