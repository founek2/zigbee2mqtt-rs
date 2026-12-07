// Bacchus Presence_Sensor_v2.6 — Bacchus presence sensor with illuminance
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Presence_Sensor_v2.6").

import "local";

device(#{
    zigbee_model: ["Presence_Sensor_v2.6"],
    model: "Presence_Sensor_v2.6",
    vendor: "Bacchus",
    description: "Bacchus presence sensor with illuminance",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        occupancy(#{ endpoint_names: ["1"] }),
        illuminance(#{ reporting: #{ min: 0, max: 3600, change: 0 } }),
        numeric(#{ name: "target_distance", unit: "cm", cluster: "msOccupancySensing", attribute: #{ id: 61445, type: 33 }, description: "Target distance", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        enum_lookup(#{ name: "target_type", lookup: [["None", 0], ["Moving", 1], ["Stationary", 2], ["Moving and stationary", 3]], cluster: "msOccupancySensing", attribute: #{ id: 61446, type: 48 }, description: "Target type", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0 } }),
        local::time_hhmm(#{ name: "local_time", cluster: "genTime", attribute: "localTime", description: "Local time", access: "STATE_GET" }),
        enum_lookup(#{ endpoint_name: "3", name: "led_mode", lookup: [["Always", 0], ["Never", 1], ["Night", 2]], cluster: "genOnOff", attribute: #{ id: 61444, type: 48 }, description: "Led working mode", access: "ALL" }),
        numeric(#{ name: "illuminance_threshold", unit: "raw", value_min: 0, value_max: 50000, cluster: "msIlluminanceMeasurement", attribute: #{ id: 61441, type: 33 }, description: "Illuminance threshold", access: "ALL" }),
        numeric(#{ name: "measurement_period", unit: "sec", value_min: 0, value_max: 30, cluster: "msOccupancySensing", attribute: #{ id: 61447, type: 33 }, description: "Illuminance threshold", access: "ALL" }),
        local::time_hhmm(#{ name: "min_time", cluster: "genTime", attribute: "dstStart", description: "Day start", access: "ALL" }),
        local::time_hhmm(#{ name: "max_time", cluster: "genTime", attribute: "dstEnd", description: "Day end", access: "ALL" }),
        local::binary_with_on_off_command(#{ endpoint_name: "1", name: "sensor", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Enable sensor", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        local::binary_with_on_off_command(#{ endpoint_name: "2", name: "day_output", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Day binding output", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        local::binary_with_on_off_command(#{ endpoint_name: "3", name: "night_output", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Night binding output", access: "STATE", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::read("genTime", ["dstEnd", "dstStart"], #{ endpoint: 1 }),
        zcl::read("msIlluminanceMeasurement", [0xf001], #{ endpoint: 1 }),
        zcl::read("msOccupancySensing", [0xf007], #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        zcl::read("genOnOff", [0xf004], #{ endpoint: 3 }),
    ],
});
