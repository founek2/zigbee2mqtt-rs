// Nous A6Z_polling — Outdoor smart socket
// Port of the zigbee-herdsman-converters definition "TS011F_plug_3" (src/devices/tuya.ts); A6Z_polling is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "A6Z_polling", ..., ["_TZ3000_266azbg3"])`.
// TS011F_plug_3 matches on these application versions (priority -1), which outranks TS011F_plug_1
// (A6Z, matched by its zigbee model) for this manufacturer.

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 160, priority: 1 },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 100, priority: 1 },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 69, priority: 1 },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 68, priority: 1 },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 65, priority: 1 },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_266azbg3", app_version: 64, priority: 1 },
    ],
    model: "A6Z_polling",
    vendor: "Nous",
    description: "Outdoor smart socket",
    ota: true,
    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, on_off_countdown: true, indicator_mode: true, child_lock: true }),
        // polling for energy on some firmware
        tuya::electricity_measurement_poll(#{ metering: #{ app_version: [100, 160, 192], sw_build_id: ["1.0.5\x00"] } }),
    ],
    configure: [
        // tuya.configureMagicPacket
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::attach_output_cluster("genOta", #{ endpoint: 1 }),
    ],
});
