// Bega Smart Dimmable Light — Dimmable light with switchable white
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/bega/light.py and ZHA's
// BegaColorTemperatureChannelSelect (zha-quirks 2.6.0, zha 2.6.0): a dimmable light whose level
// cluster has BEGA's attributes (manufacturer code 0x1105); `switchable_white` picks its warm or its
// cool white (0x4001, a boolean). ZHA shows that setting only on lights whose two color temperatures
// (0x4002, 0x4003, in kelvin) aren't 0xFFFF; it is always exposed here.

device(#{
    // by the manufacturer too, as ZHA: the model IDs alone are any maker's words
    fingerprint: [
        #{ model_id: "Smart Dimmable Light", manufacturer_name: "BEGA Gantenbrink-Leuchten KG" },
        #{ model_id: "Smart Dimmable Light Boost", manufacturer_name: "BEGA Gantenbrink-Leuchten KG" },
    ],
    model: "Smart Dimmable Light",
    vendor: "Bega",
    description: "Dimmable light with switchable white",

    extend: [
        light(),
        enum_lookup(#{ name: "switchable_white", cluster: "genLevelCtrl", attribute: #{ id: 0x4001, type: 0x10 }, lookup: [["warm_white", 0], ["cool_white", 1]], description: "White of the light: warm or cool (lights with two white channels)", manufacturer_code: 0x1105 }),
    ],
});
