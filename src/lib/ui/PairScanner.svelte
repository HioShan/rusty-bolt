<script lang="ts">
  import { statusText, tr } from "$lib/language";
  import { onMount, tick } from "svelte";
  import { readInvitation } from "$lib/qr";

  let { onread }: { onread: (value: string) => void } = $props();
  // Распознавание доступно не во всех версиях системного браузера.
  type Detector = {
    new (config: { formats: string[] }): { detect(video: HTMLVideoElement): Promise<{ rawValue: string }[]> };
  };
  const detector = (window as Window & { BarcodeDetector?: Detector }).BarcodeDetector;
  let video = $state<HTMLVideoElement>();
  let scanning = $state(false);
  let message = $state("");
  let stream: MediaStream | undefined;

  let attempt = 0;

  function stop() {
    attempt++;
    stream?.getTracks().forEach((track) => track.stop());
    stream = undefined;
    scanning = false;
  }

  onMount(() => {
    const hide = () => { if (document.hidden && stream) stop(); };
    document.addEventListener("visibilitychange", hide);
    return () => {
      document.removeEventListener("visibilitychange", hide);
      stop();
    };
  });

  async function scan() {
    if (!detector) return;
    const id = ++attempt;
    message = "";
    scanning = true;
    try {
      const reader = new detector({ formats: ["qr_code"] });
      const camera = await navigator.mediaDevices.getUserMedia({ video: { facingMode: { ideal: "environment" } }, audio: false });
      if (attempt !== id || document.hidden) {
        camera.getTracks().forEach((track) => track.stop());
        return;
      }
      stream = camera;
      await tick();
      if (attempt !== id || !video) return;
      video.srcObject = camera;
      await video.play();
      const until = Date.now() + 60000;
      while (attempt === id && Date.now() < until) {
        const results = await reader.detect(video);
        if (attempt !== id || !video) return;
        const found = results.find(({ rawValue }) => rawValue.startsWith("RB1 ") && readInvitation(rawValue));
        if (found) {
          stop();
          onread(found.rawValue);
          return;
        }
        await new Promise<void>((resolve) => { setTimeout(resolve, 220); });
      }
      if (id === attempt) message = "Код не найден. Попробуй ещё раз или вставь его вручную.";
    } catch {
      if (id === attempt) message = "Сканирование недоступно. Вставь код вручную.";
    } finally {
      if (attempt === id) stop();
    }
  }
</script>

{#if scanning}
  <video bind:this={video} muted playsinline aria-label={tr("Наведи камеру на QR-код", "Point the camera at the QR code")}></video>
  <button onclick={stop}>{tr("Закрыть камеру", "Close camera")}</button>
{:else if detector && navigator.mediaDevices}
  <button onclick={scan}>{tr("Сканировать QR-код", "Scan QR code")}</button>
{/if}
{#if message}<small role="status">{statusText(message)}</small>{/if}

<style>
  video { width: 100%; max-height: 34vh; border-radius: .7rem; background: black; }
  button { padding: .65rem; background: var(--bg); color: var(--text); font: inherit; border: 1px solid var(--line); border-radius: .7rem; cursor: pointer; }
</style>
