// Develco IOMZB-110 — IO module
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "IOMZB-110").

device(#{
    zigbee_model: ["IOMZB-110"],
    model: "IOMZB-110",
    vendor: "Develco",
    description: "IO module",
    multi_endpoint: true,

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        device_endpoints(#{ endpoints: [["l1", 112], ["l2", 113], ["l3", 114], ["l4", 115], ["l11", 116], ["l12", 117]] }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 1", access: "STATE_GET", endpoint_name: "l1", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 2", access: "STATE_GET", endpoint_name: "l2", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 3", access: "STATE_GET", endpoint_name: "l3", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        binary(#{ name: "input", cluster: "genBinaryInput", attribute: "presentValue", description: "State of input 4", access: "STATE_GET", endpoint_name: "l4", value_on: ["ON", 1], value_off: ["OFF", 0], reporting: #{ min: 0, max: "1_HOUR", change: () } }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["l11", "l12"] }),
        develco::custom_pulse_trigger(#{ endpoint_names: ["l11", "l12"] }),
    ],
});
