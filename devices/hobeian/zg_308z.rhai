// HOBEIAN ZG-308Z — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/hobeian.ts, "ZG-308Z").

device(#{
    zigbee_model: ["ZG-308Z"],
    model: "ZG-308Z",
    vendor: "HOBEIAN",
    description: "Water valve",

    exposes: [
        e::binary("switch", access::STATE_SET, "ON", "OFF").with_description("Valve on/off"),
        e::enum_("valve_status", access::STATE, ["auto", "manual", "idle"]).with_description("Valve 1 status (manual, auto, idle)"),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Valve countdown in seconds").with_value_min(0).with_value_max(86400),
        e::numeric("valve_duration", access::STATE).with_unit("s").with_description("Valve  irrigation last duration in seconds"),
        e::numeric("total_irrigation_duration", access::STATE).with_unit("s").with_description("Valve  irrigation last duration in seconds"),
        e::enum_("weather_delay", access::STATE_SET, ["cancel", "hour_12h", "hour_24h", "hour_48h", "hour_72h"]).with_description("Weather delay: No operation when raining"),
        e::enum_("current_weather", access::STATE_SET, ["sunny", "clear", "cloud", "cloudy", "rainy", "snow", "fog"]).with_description("Weather status needs to be sent to the device"),
        e::binary("weather_onoff", access::STATE_SET, "ON", "OFF").with_description("smart weather_onoff on/off"),
        e::binary("get_weather", access::STATE, "ON", "OFF").with_description("The device actively requests weather data from the gateway, and the gateway shall respond with current_weather information to the device"),
        e::enum_("weather_status", access::STATE, ["sunny", "cloudy", "rainy", "snow", "null"]).with_description("Weather information feedback received"),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "switch", "onOff"],
            [12, "valve_status", #{ lookup: #{ "auto": 0, "manual": 1, "idle": 2 } }],
            [11, "countdown", "raw"],
            [15, "valve_duration", "raw"],
            [9, "total_irrigation_duration", "raw"],
            [10, "weather_delay", #{ lookup: #{ "cancel": 0, "hour_12h": 1, "hour_24h": 2, "hour_48h": 3, "hour_72h": 4 } }],
            [13, "current_weather", #{ lookup: #{ "sunny": 0, "clear": 1, "cloud": 2, "cloudy": 3, "rainy": 4, "snow": 5, "fog": 6 } }],
            [101, "weather_status", #{ lookup: #{ "sunny": 0, "cloudy": 1, "rainy": 2, "snow": 3, "null": 4 } }],
            [14, "weather_onoff", "onOff"],
            [102, "get_weather", "onOff"],
            [7, "battery", "raw"],
        ]),
    ],
});
