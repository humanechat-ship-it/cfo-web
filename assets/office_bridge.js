import { ZetaHelperMain } from 'https://cdn.zetaoffice.net/zetaoffice_latest/zetaHelper.js';

let zHM;
window.addEventListener('load', () => {
    zHM = new ZetaHelperMain('/assets/office_thread.js', { wasmPkg: 'free', threadJsType: 'module' });
    zHM.start(() => {
        console.log("ZetaOffice Ready");

        // --- NEW: Listen for the conversion to finish ---
        zHM.thrPort.onmessage = (e) => {
            if (e.data.cmd === 'converted') {
                // 1. Read the bytes from virtual memory
                const data = zHM.FS.readFile(e.data.to);
                const blob = new Blob([ data ]);
                const url = URL.createObjectURL(blob);

                // 2. Trigger the browser download
                const a = document.createElement('a');
                a.href = url;
                a.download = e.data.to.split('/').pop();
                a.click();
                URL.revokeObjectURL(url);
                console.log("Local download complete!");
            }
        };
    });
});

window.convertLocallyWithZeta = async (file, target) => {
    const buffer = await file.arrayBuffer();
    zHM.FS.writeFile('/tmp/input', new Uint8Array(buffer));

    zHM.thrPort.postMessage({
        cmd: 'convert',
        from: '/tmp/input',
        to: `/tmp/${file.name.split('.')[ 0 ]}.${target}`, // Use original name
        target: target
    });
};