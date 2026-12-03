(() => {
    "use strict";

    const options = __OPTIONS__;
    const log = options.debug ? console.log.bind(console, "[pwa]") : () => {};

    // The install button: shown when the browser offers to install the app, hidden once it's
    // installed. Safari on iPhone and iPad has no install prompt, so it gets a short hint instead.
    const install = document.getElementById("pwa-install");

    if (install) {
        const button = install.querySelector("[data-pwa-install]");
        const hint = install.querySelector("[data-pwa-ios]");
        const DISMISSED = "erag-pwa-install-dismissed";
        let deferredPrompt = null;

        const installed = () =>
            ["standalone", "fullscreen", "minimal-ui", "window-controls-overlay"].some(
                (mode) => window.matchMedia(`(display-mode: ${mode})`).matches
            ) || window.navigator.standalone === true;
        const ios = () =>
            /iphone|ipad|ipod/i.test(navigator.userAgent) ||
            (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
        const safari = () =>
            /safari/i.test(navigator.userAgent) && !/crios|fxios|edgios|opios|gsa\//i.test(navigator.userAgent);
        const dismissed = () => {
            try {
                return window.sessionStorage.getItem(DISMISSED) === "1";
            } catch {
                return false;
            }
        };

        const show = (mode) => {
            if (installed() || dismissed()) {
                return;
            }
            install.dataset.mode = mode;
            button.hidden = mode !== "install";
            hint.hidden = mode !== "ios";
            install.hidden = false;
        };
        const hide = () => {
            install.hidden = true;
        };

        window.addEventListener("beforeinstallprompt", (event) => {
            event.preventDefault();
            deferredPrompt = event;
            show("install");
        });

        button.addEventListener("click", async () => {
            if (!deferredPrompt) {
                return;
            }
            const prompt = deferredPrompt;
            deferredPrompt = null;
            hide();
            prompt.prompt();
            const choice = await prompt.userChoice;
            log("Install prompt:", choice.outcome);
        });

        install.querySelector("[data-pwa-dismiss]").addEventListener("click", () => {
            try {
                window.sessionStorage.setItem(DISMISSED, "1");
            } catch {
                // Storage may be off; the button stays hidden on this page anyway.
            }
            hide();
        });

        window.addEventListener("appinstalled", () => {
            deferredPrompt = null;
            hide();
            log("The app was installed.");
        });

        if (ios() && safari()) {
            show("ios");
        }
    }

    if (!("serviceWorker" in navigator)) {
        log("Service workers are not supported.");
        return;
    }

    if (!window.isSecureContext) {
        log("Service workers need HTTPS, or localhost during development.");
        return;
    }

    // The update flow: a new service worker waits until the page asks it to take over. The page
    // fires `pwa:update-ready` with an `update()` function, and shows the update bar when it's on.
    const bar = document.getElementById("pwa-update");
    let updating = false;
    let reloading = false;

    const ready = (registration, worker) => {
        const update = () => {
            updating = true;
            worker.postMessage({ type: "SKIP_WAITING" });
        };

        log("A new version is ready.");
        window.dispatchEvent(new CustomEvent("pwa:update-ready", { detail: { registration, update } }));

        if (bar) {
            bar.querySelector("[data-pwa-reload]").onclick = update;
            bar.querySelector("[data-pwa-dismiss]").onclick = () => {
                bar.hidden = true;
            };
            bar.hidden = false;
        }
    };

    // Reload once the new worker has taken over, only when this page asked for the update: the
    // first install takes over too, and shouldn't reload the page.
    navigator.serviceWorker.addEventListener("controllerchange", () => {
        if (updating && !reloading) {
            reloading = true;
            window.location.reload();
        }
    });

    const register = () => {
        navigator.serviceWorker.register(options.serviceWorker, { scope: options.scope }).then(
            (registration) => {
                log("Service worker registered:", registration.scope);

                if (registration.waiting && navigator.serviceWorker.controller) {
                    ready(registration, registration.waiting);
                }

                registration.addEventListener("updatefound", () => {
                    const worker = registration.installing;
                    if (!worker) {
                        return;
                    }
                    worker.addEventListener("statechange", () => {
                        if (worker.state === "installed" && navigator.serviceWorker.controller) {
                            ready(registration, worker);
                        }
                    });
                });

                // Pages that stay open look for a new version every hour.
                window.setInterval(() => registration.update().catch(() => {}), 60 * 60 * 1000);
            },
            (error) => log("Service worker registration failed:", error)
        );
    };

    if (document.readyState === "complete") {
        register();
    } else {
        window.addEventListener("load", register);
    }
})();
