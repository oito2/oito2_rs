🌐 [English](../../en/reference/settings-sources.md) | **Português** | 🏠 [Índice](../index.md)

---

# Fontes das configurações

## Resumo

De onde vem cada valor de `SystemSettings` em cada sistema; as seções abaixo listam cada chave, arquivo e API.

| Configuração | Linux | Windows | macOS |
|---|---|---|---|
| `desktop_environment` | `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION` | — | — |
| `window_button_layout` | GSettings, `kwinrc`, `xfwm4.xml`, arquivos do COSMIC | Padrão da plataforma | Padrão da plataforma |
| `accent_color` | Portal, `kdeglobals` (KDE), GSettings (GNOME) | `UISettings` | `NSColor` |
| `color_scheme` | Portal, GSettings, `kdeglobals`, arquivo do COSMIC | `UISettings` | `AppleInterfaceStyle` |
| `high_contrast` | Portal, GSettings, `kdeglobals` | `AccessibilitySettings` | `NSWorkspace` |
| `reduce_motion` | Portal, GSettings, `kdeglobals` | `UISettings` | `NSWorkspace` |
| `text_scale_factor` | GSettings, `kcmfonts`, `xsettings.xml` | `UISettings` | `None` |
| `cursor_size` | GSettings, `kcminputrc`, `xsettings.xml`, arquivos do COSMIC e do LXQt | `None` | `None` |

## Linux — Sessão

| Variável | Campo do `RawSettings` |
|---|---|
| `XDG_CURRENT_DESKTOP` | `xdg_current_desktop` |
| `DESKTOP_SESSION` | `desktop_session` |
| `XDG_SESSION_TYPE` | `xdg_session_type` |

## Linux — GSettings

Guardados em `gsettings` por `schema/chave`, quando o schema está instalado: strings como `Text`, booleanos como `Flag`, inteiros `i`/`u` como `Int` e doubles como `Double`.

| Schema | Chave | Usada para |
|---|---|---|
| `org.gnome.desktop.wm.preferences` | `button-layout` | Layout dos botões do GNOME, Budgie, Pantheon, Unity, LXQt e desconhecido |
| `org.cinnamon.desktop.wm.preferences` | `button-layout` | Layout dos botões do Cinnamon |
| `org.mate.Marco.general` | `button-layout` | Layout dos botões do MATE |
| `org.gnome.desktop.interface` | `accent-color` | Destaque nomeado |
| `org.gnome.desktop.interface` | `gtk-theme` | Alto contraste ("highcontrast" no nome) |
| `org.gnome.desktop.interface` | `color-scheme` | Fallback do esquema de cores |
| `org.gnome.desktop.a11y.interface` | `high-contrast` | Alto contraste |
| `org.gnome.desktop.interface` | `enable-animations` | Movimento reduzido (família GNOME) |
| `org.gnome.desktop.interface` | `text-scaling-factor` | Escala de texto (família GNOME) |
| `org.gnome.desktop.interface` | `cursor-size` | Tamanho do cursor (família GNOME) |
| `org.gnome.desktop.a11y.interface` | `reduced-motion` | Movimento reduzido (GNOME 50+) |
| `org.cinnamon.desktop.interface` | `enable-animations`, `text-scaling-factor`, `cursor-size` | Movimento reduzido, escala de texto e tamanho do cursor do Cinnamon |
| `org.cinnamon` | `desktop-effects-workspace` | Movimento reduzido do Cinnamon |
| `org.mate.interface` | `enable-animations`, `gtk-enable-animations` | Movimento reduzido do MATE |
| `org.mate.font-rendering` | `dpi` | Escala de texto do MATE |
| `org.mate.peripherals-mouse` | `cursor-size` | Tamanho do cursor do MATE |

## Linux — Arquivos de configuração

Relativos a `XDG_CONFIG_HOME` (ou `$HOME/.config`); arquivos maiores que 1 MiB são ignorados.

| Arquivo | Entrada | Campo do `ConfigValues` |
|---|---|---|
| `kwinrc` | `[org.kde.kdecoration2] ButtonsOnLeft` | `kwin_buttons_on_left` |
| `kwinrc` | `[org.kde.kdecoration2] ButtonsOnRight` | `kwin_buttons_on_right` |
| `kdeglobals` | `[General] AccentColor` (`r,g,b`) | `kde_accent_color` (`#RRGGBB`) |
| `kdeglobals` | `[General] ColorScheme` | `kde_color_scheme` |
| `kdeglobals` | `[KDE] LookAndFeelPackage` | `kde_look_and_feel_package` |
| `xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml` | propriedade `button_layout` | `xfwm_button_layout` |
| `cosmic/com.system76.CosmicTk/v1/show_minimize` | `true`/`false` | `cosmic_show_minimize` |
| `cosmic/com.system76.CosmicTk/v1/show_maximize` | `true`/`false` | `cosmic_show_maximize` |
| `cosmic/com.system76.CosmicTheme.Mode/v1/is_dark` | `true`/`false` | `cosmic_is_dark` |
| `kdeglobals` | `[KDE] AnimationDurationFactor` | `kde_animation_duration_factor` (como escrito) |
| `kcmfonts` | `[General] forceFontDPI` | `kde_force_font_dpi` (como escrito) |
| `kcminputrc` | `[Mouse] cursorSize` | `kde_cursor_size` (como escrito) |
| `xfce4/xfconf/xfce-perchannel-xml/xsettings.xml` | propriedade `DPI` (`Xft/DPI`) | `xfce_dpi` (como escrito) |
| `xfce4/xfconf/xfce-perchannel-xml/xsettings.xml` | propriedade `CursorThemeSize` (`Gtk/CursorThemeSize`) | `xfce_cursor_size` (como escrito) |
| `cosmic/com.system76.CosmicComp/v1/cursor_size` | `Some(n)`, `n` ou `None` | `cosmic_cursor_size` |
| `lxqt/session.conf` | `[Mouse] cursor_size` | `lxqt_cursor_size` (como escrito) |

## Linux — Portal de configurações

`org.freedesktop.portal.Desktop`, `/org/freedesktop/portal/desktop`, interface `org.freedesktop.portal.Settings`, namespace `org.freedesktop.appearance`.

| Chave | Tipo | Campo do `RawSettings` |
|---|---|---|
| `accent-color` | `(ddd)`, componentes de 0 a 1 (fora da faixa quando não definida) | `system_accent` |
| `contrast` | `u`: 1 alto, 0 normal | `system_high_contrast` |
| `color-scheme` | `u`: 1 escuro, 2 claro, 0 sem preferência | `color_scheme` |
| `reduced-motion` | `u`: 1 reduzido, qualquer outro valor sem preferência (GNOME 50+, Plasma 6.6+) | `system_reduce_motion` |

## Windows

| API | Campo do `RawSettings` |
|---|---|
| `UISettings.GetColorValue(UIColorType::Accent)` | `system_accent` |
| `UISettings.GetColorValue(UIColorType::Background)` | `color_scheme` |
| `AccessibilitySettings.HighContrast` | `system_high_contrast` |
| `UISettings.AnimationsEnabled` (negado) | `system_reduce_motion` |
| `UISettings.TextScaleFactor` | `system_text_scale_factor` |

## macOS

| API | Campo do `RawSettings` |
|---|---|
| `NSColor.controlAccentColor` (sRGB) | `system_accent` |
| `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` | `system_high_contrast` |
| `NSWorkspace.accessibilityDisplayShouldReduceMotion` | `system_reduce_motion` |
| `AppleInterfaceStyle` de `NSUserDefaults` | `color_scheme` |
