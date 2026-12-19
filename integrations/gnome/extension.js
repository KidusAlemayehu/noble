import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';

import {NoblePanelIndicator} from './panel.js';

export default class NobleExtension extends Extension {
    enable() {
        const settings = this.getSettings();
        this._indicator = new NoblePanelIndicator({
            settings,
            onOpenPreferences: () => this.openPreferences(),
        });
        Main.panel.addToStatusArea(this.uuid, this._indicator);
    }

    disable() {
        if (this._indicator) {
            this._indicator.destroy();
            this._indicator = null;
        }
    }
}
