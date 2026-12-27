// Heiman HS2AQ-EM — Air quality monitor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2AQ-EM").

import "air_quality";

device(#{
    fingerprint: [
        #{ model_id: "HS2AQ-EM", manufacturer_name: "HEIMAN" },
        #{ model_id: "HS2AQ-EM-3.0", manufacturer_name: "HEIMAN" },
    ],
    model: "HS2AQ-EM",
    vendor: "Heiman",
    description: "Air quality monitor",

    extend: [air_quality::custom_cluster()],

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::pm25(),
        e::hcho(),
        e::voc(),
        e::aqi(),
        e::pm10(),
        e::enum_("battery_state", access::STATE, ["not_charging", "charging", "charged"]).with_category("diagnostic"),
    ],

    from_zigbee: [fz::battery(), fz::temperature(), fz::humidity(), air_quality::fz_pm25(), air_quality::fz_hcho(), air_quality::fz_air_quality()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genTime", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 1 }),
        zcl::bind("pm25Measurement", #{ endpoint: 1 }),
        zcl::bind("msFormaldehyde", #{ endpoint: 1 }),
        zcl::bind("heimanSpecificAirQuality", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::humidity(#{ endpoint: 1 }),
        zcl::report("pm25Measurement", "measuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("msFormaldehyde", "measuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "batteryState", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "pm10measuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "tvocMeasuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::report("heimanSpecificAirQuality", "aqiMeasuredValue", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        air_quality::write_time(),
    ],
});
