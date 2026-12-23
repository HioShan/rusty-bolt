<script lang="ts" module>
  // Блок module выполняется один раз на весь файл. Здесь лежит то, чем
  // пользуются другие файлы: список названий значков.

  /** Какие значки есть. */
  export type IconName = "sync" | "home" | "lessons" | "awards" | "settings" | "close" | "arrow" | "check" | "link" | "flag";
</script>

<script lang="ts">
  // Значки приложения: нарисованы линиями, цвет берут у текста вокруг.
  //
  // Пример:  <Icon name="settings" />

  // size — сторона значка. По умолчанию 1.375rem: значок растёт вместе с текстом.
  let { name, size = "1.375rem" }: { name: IconName; size?: string } = $props();
</script>

<svg class="line-icon" viewBox="0 0 24 24" style:width={size} style:height={size} aria-hidden="true">
  {#if name === "sync"}
    <path d="M4 10a8 8 0 0 1 14-4l2 3m0-5v5h-5M20 14a8 8 0 0 1-14 4l-2-3m0 5v-5h5"/>
  {:else if name === "home"}
    <path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6h-6v6H5a1 1 0 0 1-1-1z" />
  {:else if name === "lessons"}
    <path d="M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01" />
  {:else if name === "awards"}
    <!-- Гайка: шестигранник с отверстием. Так в приложении обозначены успехи. -->
    <path d="M12 3l7.8 4.5v9L12 21l-7.8-4.5v-9z" />
    <circle cx="12" cy="12" r="3.2" />
  {:else if name === "settings"}
    <circle cx="12" cy="12" r="3" />
    <path
      d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3h.1a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8v.1a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"
    />
  {:else if name === "close"}
    <path d="M6 6l12 12M18 6L6 18" />
  {:else if name === "arrow"}
    <path d="M5 12h14M13 6l6 6-6 6" />
  {:else if name === "check"}
    <path d="M5 12.5l4.5 4.5L19 7.5" />
  {:else if name === "flag"}
    <!-- Флажок: «здесь что-то не так». -->
    <path d="M6 21V4M6 4.5h11.5l-2.5 4 2.5 4H6" />
  {:else if name === "link"}
    <path d="M10 5H6a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-4M14 5h5v5M19 5l-8 8" />
  {/if}
</svg>
