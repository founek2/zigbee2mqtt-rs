// Mercator Ikuü SMD4109W-RGB-ZB — 92mm Walter downlight RGB + CCT
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SMD4109W-RGB-ZB").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3000_xr5m6kfg" },
    ],
    model: "SMD4109W-RGB-ZB",
    vendor: "Mercator Ikuü",
    description: "92mm Walter downlight RGB + CCT",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
