// Heiman HS2AQ-EF-3.0 — Air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2AQ-EF-3.0").
//
// Its PM2.5 and formaldehyde reportings are configured for attribute 0 as `UINT16` (herdsman's
// `{ID: 0x0000, type: UINT16}`), not the clusters' float.

import "air_quality";

device(#{
    fingerprint: [#{ model_id: "HS2AQ-EF-3.0", manufacturer_name: "HEIMAN" }],
    model: "HS2AQ-EF-3.0",
    vendor: "Heiman",
    description: "Air quality monitor",

    extend: [
        air_quality::custom_cluster_short(),
        battery(),
        humidity(),
        enum_lookup(#{ name: "charging_status", lookup: [["NotCharged", 0], ["Charging", 1], ["FullyCharged", 2]], cluster: "heimanSpecificAirQuality", attribute: "batteryState", description: "Current charging status", access: "STATE_GET" }),
    ],

    exposes: [e::temperature(), e::pm25(), e::hcho(), e::aqi(), e::pm10()],

    from_zigbee: [fz::temperature(), air_quality::fz_pm25(), air_quality::fz_hcho(), air_quality::fz_air_quality()],

    configure: [
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("pm25Measurement", #{ endpoint: 1 }),
        zcl::bind("msFormaldehyde", #{ endpoint: 1 }),
        zcl::bind("heimanSpecificAirQuality", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        zcl::report("pm25Measurement", #{ id: 0, type: "uint16" }, 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("msFormaldehyde", #{ id: 0, type: "uint16" }, 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "batteryState", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "pm10measuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "aqiMeasuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::read("msTemperatureMeasurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("pm25Measurement", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("msFormaldehyde", ["measuredValue"], #{ endpoint: 1 }),
        zcl::read("heimanSpecificAirQuality", ["batteryState", "pm10measuredValue", "aqiMeasuredValue"], #{ endpoint: 1 }),
        air_quality::write_time(),
    ],
});
