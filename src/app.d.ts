// Описания для TypeScript: что есть в приложении помимо обычных возможностей браузера.

declare global {
  interface Window {
    /**
     * Есть только на Android. Этот объект даёт странице часть приложения,
     * написанная для системы: src-tauri/gen/android/…/MainActivity.kt.
     */
    RustyBoltSystem?: {
      /** Отступы от краёв экрана: сверху, справа, снизу, слева — числа через запятую. */
      insets(): string;
      reminderMinute(): number;
      notificationsAllowed(): boolean;
      reminderLanguage(english: boolean): void;
      setReminder(minute: number): void;
      progressFile(code: string): void;
      networkAllowed(): boolean;
      requestNetwork(): void;
      /** Сообщает системе тему приложения, чтобы она перекрасила значки в своих полосах. */
      setDarkTheme(dark: boolean): void;
    };
    /** Вызывается системой на Android, когда отступы от краёв экрана изменились. */
    rustyBoltInsets?: (text: string) => void;
  }
}

export {};
