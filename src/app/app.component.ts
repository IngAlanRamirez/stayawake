import {
  Component,
  NgZone,
  OnDestroy,
  OnInit,
} from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";

export interface KeepAwakeStatus {
  active: boolean;
  platform: string;
  backendMode: string;
  message?: string | null;
}

export interface Preferences {
  minimizeToTray: boolean;
  keepAwakeEnabled: boolean;
  startMinimized: boolean;
}

export interface LoadPreferencesResult {
  preferences: Preferences;
  warning?: string | null;
}

@Component({
  selector: "app-root",
  templateUrl: "./app.component.html",
  styleUrl: "./app.component.css",
})
export class AppComponent implements OnInit, OnDestroy {
  status: KeepAwakeStatus | null = null;
  prefs: Preferences = {
    minimizeToTray: true,
    keepAwakeEnabled: false,
    startMinimized: true,
  };
  prefsWarning: string | null = null;
  saveError: string | null = null;
  switchError: string | null = null;
  keepBusy = false;
  private unlistenStatus: UnlistenFn | undefined;

  constructor(private zone: NgZone) {}

  async ngOnInit(): Promise<void> {
    try {
      const [status, loaded] = await Promise.all([
        invoke<KeepAwakeStatus>("get_status"),
        invoke<LoadPreferencesResult>("load_preferences"),
      ]);
      this.status = status;
      this.prefs = {
        minimizeToTray: loaded.preferences.minimizeToTray ?? true,
        keepAwakeEnabled:
          loaded.preferences.keepAwakeEnabled ?? status.active,
        startMinimized: loaded.preferences.startMinimized ?? true,
      };
      this.prefsWarning = loaded.warning ?? null;
    } catch (e) {
      console.error(e);
      this.saveError =
        e instanceof Error ? e.message : "No se pudo cargar el estado inicial.";
    }

    this.unlistenStatus = await listen<KeepAwakeStatus>(
      "status-changed",
      (event) => {
        this.zone.run(() => {
          this.status = event.payload;
          this.prefs = {
            ...this.prefs,
            keepAwakeEnabled: event.payload.active,
          };
        });
      },
    );
  }

  ngOnDestroy(): void {
    this.unlistenStatus?.();
  }

  async onKeepAwakeToggle(ev: Event): Promise<void> {
    const input = ev.target as HTMLInputElement;
    const wantOn = input.checked;
    if (!this.status) {
      input.checked = false;
      return;
    }
    if (this.keepBusy) {
      input.checked = this.status.active;
      return;
    }
    if (wantOn === this.status.active) {
      return;
    }
    this.switchError = null;
    this.keepBusy = true;
    try {
      const s = await invoke<KeepAwakeStatus>("set_keep_awake", {
        enabled: wantOn,
      });
      this.status = s;
      this.prefs = { ...this.prefs, keepAwakeEnabled: s.active };
      input.checked = s.active;
    } catch (e) {
      console.error(e);
      input.checked = this.status.active;
      this.switchError =
        e instanceof Error
          ? e.message
          : "No se pudo cambiar el estado. Revisa permisos del escritorio.";
    } finally {
      this.keepBusy = false;
    }
  }

  async onMinimizeToTrayChange(ev: Event): Promise<void> {
    const checked = (ev.target as HTMLInputElement).checked;
    this.prefs = { ...this.prefs, minimizeToTray: checked };
    await this.persistPreferences();
  }

  async onStartMinimizedChange(ev: Event): Promise<void> {
    const checked = (ev.target as HTMLInputElement).checked;
    this.prefs = { ...this.prefs, startMinimized: checked };
    await this.persistPreferences();
  }

  dismissPrefsWarning(): void {
    this.prefsWarning = null;
  }

  dismissSwitchError(): void {
    this.switchError = null;
  }

  dismissSaveError(): void {
    this.saveError = null;
  }

  private async persistPreferences(): Promise<void> {
    this.saveError = null;
    try {
      const saved = await invoke<Preferences>("save_preferences", {
        preferences: this.prefs,
      });
      this.prefs = { ...saved };
    } catch (e) {
      console.error(e);
      this.saveError =
        e instanceof Error
          ? e.message
          : "No se pudieron guardar las preferencias.";
      try {
        const loaded = await invoke<LoadPreferencesResult>("load_preferences");
        this.prefs = {
          minimizeToTray: loaded.preferences.minimizeToTray ?? true,
          keepAwakeEnabled:
            loaded.preferences.keepAwakeEnabled ?? this.status?.active ?? false,
          startMinimized: loaded.preferences.startMinimized ?? true,
        };
      } catch {
        /* ignore */
      }
    }
  }
}
