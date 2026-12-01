🌐 [English](../../en/architecture/readers.md) | **Português** | 🏠 [Índice](../index.md)

---

# Leitores

`read_raw_settings()` chama o leitor da plataforma em execução (`crates/oito2_settings/src/{linux,windows,macos}/`). Todo leitor devolve um `RawSettings` e nunca falha.

## Linux

`linux::read` preenche, em ordem:

1. **Variáveis de sessão** — `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION`, `XDG_SESSION_TYPE`.
2. **GSettings** (`linux/gsettings.rs`) — cada `(schema, chave)` de `oito2_foundation::raw::GSETTINGS_KEYS` cujo schema está instalado e tem a chave. O GIO aborta o processo diante de schema ou chave desconhecidos, então `SettingsSchemaSource::lookup` e `has_key` rodam antes. Valores texto, booleanos, inteiros (`i`, `u`) e doubles são guardados, por `schema/chave`.
3. **Arquivos de configuração** (`config.rs`) — em `XDG_CONFIG_HOME` quando é um caminho absoluto, senão em `$HOME/.config`. Cada arquivo de `raw::files` é lido quando existe, é um arquivo regular e tem no máximo 1 MiB, e é interpretado pelo `parsers.rs` (grupos INI para `kwinrc`, `kdeglobals`, `kcmfonts`, `kcminputrc` e o `session.conf` do LXQt, as propriedades XML do xfconf de `xfwm4.xml` e `xsettings.xml`, `true`/`false` e `Some(n)` para o COSMIC); cada arquivo é lido uma vez.
4. **Portal de configurações** (`linux/portal.rs`) — numa thread própria enquanto o GSettings e os arquivos são lidos, uma única chamada `org.freedesktop.portal.Settings.ReadAll` na conexão compartilhada do barramento de sessão para o namespace `org.freedesktop.appearance` (quando vários backends do portal o informam, vence o primeiro que tem a chave), com as chaves `accent-color` (`(ddd)`, componentes de 0 a 1), `contrast` (`u`, 1 é alto), `color-scheme` (`u`: 1 escuro, 2 claro, 0 sem preferência) e `reduced-motion` (`u`, 1 é reduzido) de `org.freedesktop.appearance`. A chamada expira em 1 s, e então todos os valores do portal contam como ausentes até o observador ler de novo no `SettingChanged` do portal; sem barramento ou portal, nada muda.

## Windows

`windows::read` (`windows/mod.rs`):

- `UISettings.GetColorValue(Accent)` → `system_accent`.
- `UISettings.GetColorValue(Background)` → `color_scheme`: `Light` quando `(5·G + 2·R + B) / 8 > 128`, senão `Dark`.
- `AccessibilitySettings.HighContrast` → `system_high_contrast`.
- `UISettings.AnimationsEnabled` → `system_reduce_motion` (verdadeiro quando as animações estão desligadas).
- `UISettings.TextScaleFactor` ("Tamanho do texto", de 1.0 a 2.25) → `system_text_scale_factor`.

## macOS

`macos::read` (`macos/mod.rs`):

- `NSColor.controlAccentColor` convertida para sRGB → `system_accent`.
- `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` → `system_high_contrast`.
- `NSWorkspace.accessibilityDisplayShouldReduceMotion` → `system_reduce_motion`. O macOS não tem escala de texto do sistema, então `system_text_scale_factor` fica `None`.
- `AppleInterfaceStyle` de `NSUserDefaults.standardUserDefaults` → `color_scheme`: `Dark` quando vale `Dark`, senão `Light`. O user default é lido no lugar de `NSApp.effectiveAppearance`, que exige um `NSApplication` em execução.

## Outras plataformas

`read_raw_settings` devolve `RawSettings::default()`.
