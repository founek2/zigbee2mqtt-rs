// Nous P8Z — GU10 RGB spot bulb
// Port of the zigbee-herdsman-converters definition "TS0505B_1" (src/devices/tuya.ts); P8Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "P8Z", ..., ["_TZ3210_r3wubmyh"])`.

device(#{
    fingerprint: [#{ model_id: "TS0505B", manufacturer_name: "_TZ3210_r3wubmyh" }],
    model: "P8Z",
    vendor: "Nous",
    description: "GU10 RGB spot bulb",

    // tzLocal.TS0505B_1_transitionFixesOnOffBrightness: transition 0 behaves like 1 s on this light,
    // and an off with transition overrides a following on
    to_zigbee: [tz::light_onoff_brightness(#{ transition_fix: true })],

    extend: [tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true })],

    configure: [zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 })],
});
