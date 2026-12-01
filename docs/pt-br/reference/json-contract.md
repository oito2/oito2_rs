🌐 [English](../../en/reference/json-contract.md) | **Português** | 🏠 [Índice](../index.md)

---

# Contrato JSON

Com a feature `serde`, os tipos são serializados no JSON que os plugins Tauri do oito2 enviam ao webview. Campos novos são sempre opcionais; a desserialização preenche os campos ausentes com os valores padrão.

## Nomes

| Tipo | Formato | Valores |
|---|---|---|
| `OperatingSystem` | minúsculas | `android`, `fuchsia`, `ios`, `linux`, `macos`, `windows` |
| `DesktopEnvironment` | minúsculas | `gnome`, `kde`, `xfce`, `budgie`, `cosmic`, `cinnamon`, `mate`, `lxqt`, `pantheon`, `unity`, `unknown` |
| `WindowButton` | minúsculas | `minimize`, `maximize`, `close` |
| `WindowControlStyle` | minúsculas | `gnome`, `breeze`, `xfwm`, `cosmic`, `windows`, `macos`, `none` |
| `DecorationMode` | kebab-case | `native`, `undecorated`, `gtk-headerless` |
| `AccentColor` | minúsculas | `blue`, `teal`, `green`, `yellow`, `orange`, `red`, `pink`, `purple`, `slate` |
| `ColorScheme`, `Density` | minúsculas | `light`, `dark`; `pointer`, `touch` |
| `SettingValue` | sem tag | uma string, um booleano ou um número JSON (`Int` para inteiros, `Double` para números com fração ou expoente) |

## `RawSettings`

```json
{
  "xdgCurrentDesktop": "ubuntu:GNOME",
  "desktopSession": "ubuntu",
  "xdgSessionType": "wayland",
  "gsettings": {
    "org.gnome.desktop.wm.preferences/button-layout": "appmenu:minimize,maximize,close",
    "org.gnome.desktop.a11y.interface/high-contrast": false,
    "org.gnome.desktop.interface/text-scaling-factor": 1.25,
    "org.gnome.desktop.interface/cursor-size": 24
  },
  "config": {
    "kwinButtonsOnLeft": null,
    "kwinButtonsOnRight": null,
    "kdeAccentColor": null,
    "kdeColorScheme": null,
    "kdeLookAndFeelPackage": null,
    "xfwmButtonLayout": null,
    "cosmicShowMinimize": null,
    "cosmicShowMaximize": null,
    "cosmicIsDark": null,
    "kdeAnimationDurationFactor": null,
    "kdeForceFontDpi": null,
    "kdeCursorSize": null,
    "xfceDpi": null,
    "xfceCursorSize": null,
    "cosmicCursorSize": null,
    "lxqtCursorSize": null
  },
  "systemAccent": "#3584E4",
  "systemHighContrast": false,
  "colorScheme": "dark",
  "systemReduceMotion": null,
  "systemTextScaleFactor": null
}
```

`colorScheme`, `xdgSessionType`, `systemReduceMotion`, `systemTextScaleFactor`, os valores numéricos de `gsettings` e os campos de `config` depois de `kdeColorScheme`, exceto `xfwmButtonLayout` e as flags de botões do COSMIC, são acréscimos do oito2_rs ao contrato original dos plugins.

## `SystemSettings`

```json
{
  "platform": { "os": "linux", "isWeb": false },
  "desktopEnvironment": "gnome",
  "windowControlStyle": "gnome",
  "windowButtonLayout": { "leading": [], "trailing": ["minimize", "maximize", "close"] },
  "accentColor": "#3584E4",
  "colorScheme": "dark",
  "highContrast": false,
  "reduceMotion": null,
  "textScaleFactor": null,
  "cursorSize": null
}
```

## `Error` (`oito2_settings`)

Só serializado:

```json
{ "kind": "unsupported", "message": "unsupported: watching the settings on this platform" }
```

`kind` é `unsupported` ou `internal`; `message` é o texto de exibição do erro.
