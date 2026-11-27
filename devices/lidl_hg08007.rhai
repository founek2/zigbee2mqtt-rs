// Lidl HG08007 — Livarno Home outdoor LED band
// Port of the zigbee-herdsman-converters definition "TS0505B_1" (src/devices/tuya.ts); HG08007 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Lidl", "HG08007", ..., ["_TZ3210_zbabx9wh"])`.

device(#{
    fingerprint: [#{ model_id: "TS0505B", manufacturer_name: "_TZ3210_zbabx9wh" }],
    model: "HG08007",
    vendor: "Lidl",
    description: "Livarno Home outdoor LED band",

    // tzLocal.TS0505B_1_transitionFixesOnOffBrightness: transition 0 behaves like 1 s on this light,
    // and an off with transition overrides a following on
    to_zigbee: [tz::light_onoff_brightness(#{ transition_fix: true })],

    extend: [tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true })],

    configure: [zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 })],
});
