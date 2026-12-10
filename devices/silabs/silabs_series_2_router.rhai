// Silabs Silabs series 2 router — Silabs series 2 adapter with router firmware
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "Silabs series 2 router").

device(#{
    fingerprint: [
        #{ model_id: "ZGA008", manufacturer_name: "Aeotec", app_version: 200 },
        #{ model_id: "ZB-GW04", manufacturer_name: "easyiot", app_version: 200 },
        #{ model_id: "ZB-GW04-1v1", manufacturer_name: "easyiot", app_version: 200 },
        #{ model_id: "ZB-GW04-1v2", manufacturer_name: "easyiot", app_version: 200 },
        #{ model_id: "ZBM-MG24", manufacturer_name: "Inswift", app_version: 200 },
        #{ model_id: "ZBM-MG21", manufacturer_name: "Inswift", app_version: 200 },
        #{ model_id: "SkyConnect", manufacturer_name: "NabuCasa", app_version: 200 },
        #{ model_id: "ZBT-2", manufacturer_name: "NabuCasa", app_version: 200 },
        #{ model_id: "SLZB-06M", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-06MU", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-06MG24", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-06MG24U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-06MG26", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-06MG26U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-07", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-07MG24", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-07MG26", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-MR1U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-MR2U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-MR3U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-MR4U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "SLZB-MR5U", manufacturer_name: "SMLIGHT", app_version: 200 },
        #{ model_id: "DONGLE-E", manufacturer_name: "SONOFF", app_version: 200 },
        #{ model_id: "Dongle-LMG21", manufacturer_name: "SONOFF", app_version: 200 },
        #{ model_id: "Dongle-M", manufacturer_name: "SONOFF", app_version: 200 },
        #{ model_id: "Dongle-PMG24", manufacturer_name: "SONOFF", app_version: 200 },
        #{ model_id: "MGM240P", manufacturer_name: "SparkFun", app_version: 200 },
        #{ model_id: "MGM24", manufacturer_name: "TubesZB", app_version: 200 },
        #{ model_id: "BM24", manufacturer_name: "TubesZB", app_version: 200 },
        #{ model_id: "V6", manufacturer_name: "EGONY", app_version: 200 },
    ],
    model: "Silabs series 2 router",
    vendor: "Silabs",
    description: "Silabs series 2 adapter with router firmware",
    disable_default_response: true,

    exposes: [
        e::enum_("reset", access::SET, ["reset"]).with_description("Resets and launches the bootloader for flashing. If USB, ensure the device is already connected to the machine where you intend to flash it before triggering this."),
    ],

    extend: [
        link_quality(#{ reporting: true }),
    ],
});
