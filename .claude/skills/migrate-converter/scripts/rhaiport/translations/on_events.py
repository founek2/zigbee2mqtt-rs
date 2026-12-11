"""onEvent handlers recognised by their source (whitespace collapsed) -> an extend."""

ON_EVENTS = {
    # lib/legrand.ts readInitialBatteryState
    'async (event) => { if (event.type === "deviceAnnounce") { const endpoint = event.data.device.getEndpoint(1); '
    'await endpoint.read("genPowerCfg", ["batteryVoltage"], exports.legrandOptions); } }': "legrand::read_initial_battery_state()",
    # legrand.ts 412015 / 412175: m.reconfigureReportingsOnDeviceAnnounce written out
    'async (event) => { /** * The DIN power consumption module loses the configure reporting * after device restart/powerloss. * * We reconfigure the reporting at deviceAnnounce. */ if (event.type === "deviceAnnounce") { for (const endpoint of event.data.device.endpoints) { for (const c of endpoint.configuredReportings) { await endpoint.configureReporting(c.cluster.name, [ { // @ts-expect-error dynamic, expected correct since already applied attribute: c.attribute.name, minimumReportInterval: c.minimumReportInterval, maximumReportInterval: c.maximumReportInterval, reportableChange: c.reportableChange, }, ]); } } } }': "reconfigure_reportings_on_device_announce()",
    # lidl.ts PSBZS A1: after a successful interview, reset frost guard and frost alarm (a
    # failure is ignored)
    'async (event) => { if (event.type === "deviceInterview" && event.data.status === "successful") { // dirty hack: reset frost guard & frost alarm to get the initial state // wait 10 seconds to ensure configure is done await utils.sleep(10000); const endpoint = event.data.device.getEndpoint(1); try { await tuya.sendDataPointBool(endpoint, 109, false); await tuya.sendDataPointBool(endpoint, 108, false); } catch { // ignore, just prevent any crashes } } }': 'extend(#{ on_event: [#{ events: ["deviceInterview:successful"], actions: [zcl::wait(10000), '
    "zcl::for_endpoints([1], [zcl::attempt([tuya::send_dp(109, tuya::DP_BOOL, false), "
    "tuya::send_dp(108, tuya::DP_BOOL, false)])])] }] })",
}
