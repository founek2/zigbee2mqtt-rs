// Bacchus Water_Station — Water_Station
// Port of the zigbee-herdsman-converters definition (src/devices/bacchus.ts, "Water_Station").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "Water_Station", manufacturer_name: "Bacchus" },
        #{ model_id: "Water_Station.Modkam", manufacturer_name: "Bacchus" },
    ],
    model: "Water_Station",
    vendor: "Bacchus",
    description: "Water_Station",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5], ["6", 6]] }),
        local::binary_with_on_off_command(#{ endpoint_name: "1", name: "pump_1", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Enable first pump", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        numeric(#{ endpoint_names: ["1"], name: "pump_1_duration", unit: "sec", value_min: 0, value_max: 600, cluster: "genOnOff", attribute: #{ id: 61443, type: 33 }, description: "Duration of pump 1", access: "ALL" }),
        local::binary_with_on_off_command(#{ endpoint_name: "2", name: "pump_2", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Enable second pump", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        numeric(#{ endpoint_names: ["2"], name: "pump_3_duration", unit: "sec", value_min: 0, value_max: 600, cluster: "genOnOff", attribute: #{ id: 61443, type: 33 }, description: "Duration of pump 2", access: "ALL" }),
        local::binary_with_on_off_command(#{ endpoint_name: "3", name: "pump_3", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Enable third pump", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        numeric(#{ endpoint_names: ["3"], name: "pump_3_duration", unit: "sec", value_min: 0, value_max: 600, cluster: "genOnOff", attribute: #{ id: 61443, type: 33 }, description: "Duration of pump 3", access: "ALL" }),
        local::binary_with_on_off_command(#{ endpoint_name: "4", name: "pump_all", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Enable all pumps", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        local::binary_with_on_off_command(#{ endpoint_name: "5", name: "beeper", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: "onOff", description: "Beeper", access: "ALL", reporting: #{ min: 0, max: 3600, change: 0, attribute: "onOff" } }),
        binary(#{ endpoint_name: "1", name: "beeper_on_leak", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genOnOff", attribute: #{ id: 61445, type: 16 }, description: "Beeper", access: "ALL" }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"], manufacturer_zone_attributes: [#{ bit: 1, name: "full", value_on: true, value_off: false, description: "Indicates whether the water tank is full" }] }),
    ],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 6 }),
    ],
});
