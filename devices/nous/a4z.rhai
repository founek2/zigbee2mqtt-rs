// Nous A4Z — 2 gang outdoor plug
// Port of the zigbee-herdsman-converters definition "TS011F_4" (src/devices/tuya.ts); A4Z is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "A4Z", ..., ["_TZ3000_rqbjepe8", ...])`.

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_rqbjepe8" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_uwkja6z1" },
    ],
    model: "A4Z",
    vendor: "Nous",
    description: "2 gang outdoor plug",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,
    multi_endpoint_skip: ["energy", "current", "voltage", "power"],
    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, indicator_mode: true, child_lock: true, endpoints: ["l1", "l2"] }),
        tuya::electricity_measurement_poll(),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
