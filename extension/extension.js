// SPDX-License-Identifier: GPL-3.0-or-later
// Chỉ nạp CSS. Không sửa actor nào của shell.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import St from 'gi://St';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const WEIGHT_SELECTORS = '#panel StLabel, .popup-menu StLabel, .quick-settings StLabel, .message StLabel';
const SHADOW_SELECTORS = '.quick-settings StLabel, .quick-toggle StLabel, .quick-slider StLabel';

export default class TahoeGlassExtension extends Extension {
    enable() {
        this._settings = this.getSettings();
        this._file = Gio.File.new_for_path(
            GLib.build_filenamev([GLib.get_user_runtime_dir(), 'tahoe-glass-dynamic.css']));
        this._loaded = false;
        this._changedId = this._settings.connect('changed', () => this._reload());
        this._reload();
    }

    disable() {
        this._settings.disconnect(this._changedId);
        this._unload();
        try {
            this._file.delete(null);
        } catch (_e) {
            // File đã không còn: không sao.
        }
        this._settings = null;
        this._file = null;
    }

    _css() {
        const weight = Math.min(900, Math.max(100, this._settings.get_int('font-weight')));
        let css = `${WEIGHT_SELECTORS} { font-weight: ${weight} !important; }\n`;
        if (this._settings.get_boolean('text-shadow'))
            css += `${SHADOW_SELECTORS} { text-shadow: 0 1px 3px rgba(0,0,0,0.35) !important; }\n`;
        return css;
    }

    _theme() {
        return St.ThemeContext.get_for_stage(global.stage).get_theme();
    }

    _unload() {
        if (this._loaded) {
            this._theme().unload_stylesheet(this._file);
            this._loaded = false;
        }
    }

    _reload() {
        this._unload();
        try {
            this._file.replace_contents(
                new TextEncoder().encode(this._css()), null, false,
                Gio.FileCreateFlags.REPLACE_DESTINATION, null);
            this._theme().load_stylesheet(this._file);
            this._loaded = true;
        } catch (e) {
            console.error(`tahoe-glass: không nạp được CSS động: ${e}`);
        }
    }
}
