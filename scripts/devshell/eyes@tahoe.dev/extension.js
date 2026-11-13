// SPDX-License-Identifier: GPL-3.0-or-later
// Chỉ dùng trong shell thử của scripts/dev-shot.sh. Không bao giờ được đóng gói.
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

export default class Eyes extends Extension {
    enable() {
        global.context.unsafe_mode = true;
    }

    disable() {
        global.context.unsafe_mode = false;
    }
}
