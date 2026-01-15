/* -*- Mode: JS; tab-width: 2; indent-tabs-mode: nil; js-indent-level: 2; fill-column: 100 -*- */
// SPDX-License-Identifier: MIT

// Debugging note:
// Switch the web worker in the browsers debug tab to debug this code.
// It's the "em-pthread" web worker with the most memory usage, where "zetajs" is defined.

// JS mode: module
import { ZetaHelperThread } from './assets/vendor/zetajs/zetaHelper.js';


// global variables - zetajs environment:
const zHT = new ZetaHelperThread();
const zetajs = zHT.zetajs;
const css = zHT.css;

// = global variables (some are global for easier debugging) =
// common variables:
let xModel;
// example specific:
let bean_hidden, bean_overwrite, bean_pdf_export, from, to;

// Export variables for debugging. Available for debugging via:
//   globalThis.zetajsStore.threadJsContext
export { zHT, xModel, bean_hidden, bean_overwrite, bean_pdf_export, from, to };


function demo() {
    bean_hidden = new css.beans.PropertyValue({ Name: 'Hidden', Value: true });
    bean_overwrite = new css.beans.PropertyValue({ Name: 'Overwrite', Value: true });
    bean_pdf_export = new css.beans.PropertyValue({ Name: 'FilterName', Value: 'writer_pdf_Export' });

    zHT.thrPort.onmessage = (e) => {
        switch (e.data.cmd) {
            case 'convert':

                try {
                    from = e.data.from;
                    to = e.data.to;
                    const target = e.data.target;

                    // DYNAMIC FILTER SELECTOR
                    let filter = 'writer_pdf_Export';
                    if (from.endsWith('.csv') || from.endsWith('.xls')) filter = 'calc_pdf_Export';
                    if (target === 'txt') filter = 'Text (encoded)';

                    const filter_prop = new css.beans.PropertyValue({ Name: 'FilterName', Value: filter });

                    xModel = zHT.desktop.loadComponentFromURL('file://' + from, '_blank', 0, [ bean_hidden ]);
                    xModel.storeToURL('file://' + to, [ bean_overwrite, filter_prop ]);

                    // Notify bridge that we are done
                    zHT.thrPort.postMessage({ cmd: 'converted', to: to });
                } catch (err) {
                    console.error("Zeta conversion failed", err);
                }

            default:
                throw Error('Unknown message command: ' + e.data.cmd);
        }
    }

    zHT.thrPort.postMessage({ cmd: 'start' });
}

demo();  // launching demo

/* vim:set shiftwidth=2 softtabstop=2 expandtab cinoptions=b1,g0,N-s cinkeys+=0=break: */
