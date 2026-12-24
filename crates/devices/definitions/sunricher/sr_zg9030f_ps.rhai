// Sunricher SR-ZG9030F-PS — Smart human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["HK-SENSOR-PRE"],
    model: "SR-ZG9030F-PS",
    vendor: "Sunricher",
    description: "Smart human presence sensor",

    extend: [
        illuminance(#{ scale: "raw" }),
        occupancy(),
        commands_on_off(),
        custom_cluster("sunricherSensor", 64651, #{ "indicatorLight": #{ id: 61441, type: 32, write: true, max: 255 }, "detectionArea": #{ id: 61442, type: 32, write: true, max: 255 }, "illuminanceThreshold": #{ id: 61444, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4619 }),
        local::indicator_light(),
        numeric(#{ name: "detection_area", cluster: "sunricherSensor", attribute: "detectionArea", description: "Detection area range (default: 50%)", value_min: 0, value_max: 100, value_step: 1, unit: "%", access: "ALL", entity_category: "config" }),
        numeric(#{ name: "illuminance_threshold", cluster: "sunricherSensor", attribute: "illuminanceThreshold", description: "Illuminance threshold for triggering (default: 100)", value_min: 10, value_max: 100, value_step: 1, unit: "lx", access: "ALL", entity_category: "config" }),
    ],
});
