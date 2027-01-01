// LiXee ZLinky_TIC — Lixee ZLinky
// Port of the zigbee-herdsman-converters definition (src/devices/lixee.ts, "ZLinky_TIC").
//
// The exposes, the reportings configure sets up and the attributes the poll reads all follow
// herdsman's `getCurrentConfig`: the meter's mode (historique / standard), its phases and whether
// it produces come from the options, else from the cached `linkyMode`; the tariff from the
// `tarif` option, else from the cached `currentTarif`, removes what the tariff doesn't have; then
// the `tic_command_whitelist` option. zigbee2mqtt computes the exposes each time it publishes
// them; here a responder signals a change when `linkyMode` or `currentTarif` arrives with another
// value than the last one (the first after a start always counts).

// herdsman's `exposedData`: allPhaseData, singlePhaseData, threePhasesData, legacyData
// (`cluster`, `att`, `reportable`, `report`, `onlyProducer`, `linkyPhase`, `linkyMode` and the expose:
// type, name (also its label), property, description, unit)
const DATA = [
    #{ cluster: "seMetering", att: "currentSummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EAST", "current_summ_delivered", "Total active power delivered", "kWh"] },
    #{ cluster: "seMetering", att: "currentSummReceived", reportable: true, report: #{ change: 100 }, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "EAIT", "current_summ_received", "Total active power injected", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier1SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF01", "current_tier1_summ_delivered", "Total provider active power delivered (index 01)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier2SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF02", "current_tier2_summ_delivered", "Total provider active power delivered (index 02)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier3SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF03", "current_tier3_summ_delivered", "Total provider active power delivered (index 03)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier4SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF04", "current_tier4_summ_delivered", "Total provider active power delivered (index 04)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier5SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF05", "current_tier5_summ_delivered", "Total provider active power delivered (index 05)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier6SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF06", "current_tier6_summ_delivered", "Total provider active power delivered (index 06)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier7SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF07", "current_tier7_summ_delivered", "Total provider active power delivered (index 07)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier8SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF08", "current_tier8_summ_delivered", "Total provider active power delivered (index 08)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier9SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF09", "current_tier9_summ_delivered", "Total provider active power delivered (index 09)", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier10SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASF10", "current_tier10_summ_delivered", "Total provider active power delivered (index 10)", "kWh"] },
    #{ cluster: "seMetering", att: "meterSerialNumber", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "ADSC", "meter_serial_number", "Serial Number", ()] },
    #{ cluster: "seMetering", att: "siteId", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "PRM", "site_id", "PRM number", ()] },
    #{ cluster: "seMeterIdentification", att: "availablePower", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "PREF", "available_power", "Apparent power of reference", "kVA"] },
    #{ cluster: "seMeterIdentification", att: "powerThreshold", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "PCOUP", "power_threshold", "Apparent power threshold", "kVA"] },
    #{ cluster: "seMeterIdentification", att: "softwareRevision", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "VTIC", "software_revision", "Customer tele-information protocol version", ()] },
    #{ cluster: "haElectricalMeasurement", att: "activePower", reportable: true, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "CCASN", "active_power", "Current point of the active load curve drawn", "W"] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerPhB", reportable: true, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "CCASN-1", "active_power_ph_b", "Previous point of the active load curve drawn", "W"] },
    #{ cluster: "haElectricalMeasurement", att: "averageRmsVoltageMeasPeriod", reportable: true, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "UMOY1", "average_rms_voltage_meas_period", "Average RMS voltage (phase 1)", "V"] },
    #{ cluster: "haElectricalMeasurement", att: "totalReactivePower", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "ERQ1", "total_reactive_power", "Total reactive power (Q1)", "VArh"] },
    #{ cluster: "haElectricalMeasurement", att: "reactivePower", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "ERQ2", "reactive_power", "Total reactive power (Q2)", "VArh"] },
    #{ cluster: "haElectricalMeasurement", att: "reactivePowerPhB", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "ERQ3", "reactive_power_ph_b", "Total reactive power (Q3)", "VArh"] },
    #{ cluster: "haElectricalMeasurement", att: "reactivePowerPhC", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "ERQ4", "reactive_power_ph_c", "Total reactive power (Q4)", "VArh"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrent", reportable: true, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "IRMS1", "rms_current", "RMS current", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsVoltage", reportable: true, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "URMS1", "rms_voltage", "RMS voltage", "V"] },
    #{ cluster: "liXeePrivate", att: "activeEnergyOutD01", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASD01", "active_energy_out_d01", "Active energy withdrawn Distributor (index 01)", "kWh"] },
    #{ cluster: "liXeePrivate", att: "activeEnergyOutD02", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASD02", "active_energy_out_d02", "Active energy withdrawn Distributor (index 02)", "kWh"] },
    #{ cluster: "liXeePrivate", att: "activeEnergyOutD03", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASD03", "active_energy_out_d03", "Active energy withdrawn Distributor (index 03)", "kWh"] },
    #{ cluster: "liXeePrivate", att: "activeEnergyOutD04", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "EASD04", "active_energy_out_d04", "Active energy withdrawn Distributor (index 04)", "kWh"] },
    #{ cluster: "liXeePrivate", att: "currentDate", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "DATE", "current_date", "Current date and time", ()] },
    #{ cluster: "liXeePrivate", att: "currentIndexTarif", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "NTARF", "current_index_tarif", "Current tariff index number", ()] },
    #{ cluster: "liXeePrivate", att: "currentPrice", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "LTARF", "current_price", "Current supplier price label", ()] },
    #{ cluster: "liXeePrivate", att: "currentTarif", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "NGTF", "current_tarif", "Supplier pricing schedule name", ()] },
    #{ cluster: "liXeePrivate", att: "daysNumberCurrentCalendar", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "NJOURF", "days_number_current_calendar", "Current day number supplier calendar", ()] },
    #{ cluster: "liXeePrivate", att: "daysNumberNextCalendar", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "NJOURF+1", "days_number_next_calendar", "Next day number supplier calendar", ()] },
    #{ cluster: "liXeePrivate", att: "daysProfileCurrentCalendar", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "PJOURF+1", "days_profile_current_calendar", "Profile of the next supplier calendar day", ()] },
    #{ cluster: "liXeePrivate", att: "daysProfileNextCalendar", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "PPOINTE1", "days_profile_next_calendar", "Profile of the next check-in day", ()] },
    #{ cluster: "liXeePrivate", att: "injectedActiveLoadN", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "CCAIN", "injected_active_load_n", "Point n of the withdrawn active load curve", "W"] },
    #{ cluster: "liXeePrivate", att: "injectedActiveLoadN1", reportable: false, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "CCAIN-1", "injected_active_load_n1", "Point n-1 of the withdrawn active load curve", "W"] },
    #{ cluster: "liXeePrivate", att: "injectedVA", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "SINSTI", "injected_v_a", "Instantaneous apparent power injected", "VA"] },
    #{ cluster: "liXeePrivate", att: "injectedVAMaxN", reportable: true, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "SMAXIN", "injected_v_a_max_n", "Apparent power max. injected n", "VA"] },
    #{ cluster: "liXeePrivate", att: "injectedVAMaxN1", reportable: false, only_producer: true, phase: "both", mode: "standard", expose: ["numeric", "SMAXIN-1", "injected_v_a_max_n1", "Apparent power max. injected n-1", "VA"] },
    #{ cluster: "liXeePrivate", att: "message1", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "MSG1", "message1", "Message short", ()] },
    #{ cluster: "liXeePrivate", att: "message2", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "MSG2", "message2", "Message ultra-short", ()] },
    #{ cluster: "liXeePrivate", att: "relais", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "RELAIS", "relais", (), ()] },
    #{ cluster: "liXeePrivate", att: "startMobilePoint1", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "DPM1", "start_mobile_point1", "Start mobile point 1", ()] },
    #{ cluster: "liXeePrivate", att: "startMobilePoint2", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "DPM2", "start_mobile_point2", "Start mobile point 2", ()] },
    #{ cluster: "liXeePrivate", att: "startMobilePoint3", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "DPM3", "start_mobile_point3", "Start mobile point 3", ()] },
    #{ cluster: "liXeePrivate", att: "statusRegister", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["text", "STGE", "status_register", "Register of Statutes", ()] },
    #{ cluster: "liXeePrivate", att: "stopMobilePoint1", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "FPM1", "stop_mobile_point1", "Stop mobile point 1", ()] },
    #{ cluster: "liXeePrivate", att: "stopMobilePoint2", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "FPM2", "stop_mobile_point2", "Stop mobile point 2", ()] },
    #{ cluster: "liXeePrivate", att: "stopMobilePoint3", reportable: false, only_producer: false, phase: "both", mode: "standard", expose: ["numeric", "FPM3", "stop_mobile_point3", "Stop mobile point 3", ()] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerMax", reportable: true, only_producer: false, phase: "single_phase", mode: "standard", expose: ["numeric", "SMAXSN", "active_power_max", "Apparent power delivered peak", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "apparentPower", reportable: true, only_producer: false, phase: "single_phase", mode: "standard", expose: ["numeric", "SINSTS", "apparent_power", "Immediate apparent power delivered", "VA"] },
    #{ cluster: "liXeePrivate", att: "drawnVAMaxN1", reportable: false, only_producer: false, phase: "single_phase", mode: "standard", expose: ["numeric", "SMAXSN-1", "drawn_v_a_max_n1", "Apparent power max. draw-off n-1", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerMax", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN1", "active_power_max", "Apparent power delivered peak (phase 1)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerMaxPhB", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN2", "active_power_max_ph_b", "Apparent power delivered peak (phase 2)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerMaxPhC", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN3", "active_power_max_ph_c", "Apparent power delivered peak (phase 3)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "apparentPower", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SINSTS1", "apparent_power", "Immediate apparent power delivered (phase 1)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "apparentPowerPhB", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SINSTS2", "apparent_power_ph_b", "Immediate apparent power delivered (phase 2)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "apparentPowerPhC", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SINSTS3", "apparent_power_ph_c", "Immediate apparent power delivered (phase 3)", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "totalApparentPower", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SINSTS", "total_apparent_power", "Total immediate apparent power delivered", "VA"] },
    #{ cluster: "haElectricalMeasurement", att: "averageRmsVoltageMeasPeriodPhC", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "UMOY3", "average_rms_voltage_meas_period_ph_c", "Average RMS voltage (phase 3)", "V"] },
    #{ cluster: "haElectricalMeasurement", att: "averageRmsVoltageMeasurePeriodPhB", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "UMOY2", "average_rms_voltage_measure_period_ph_b", "Average RMS voltage (phase 2)", "V"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentPhB", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "IRMS2", "rms_current_ph_b", "RMS current (phase 2)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentPhC", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "IRMS3", "rms_current_ph_c", "RMS current (phase 3)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsVoltagePhB", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "URMS2", "rms_voltage_ph_b", "RMS voltage (phase 2)", "V"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsVoltagePhC", reportable: true, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "URMS3", "rms_voltage_ph_c", "RMS voltage (phase 3)", "V"] },
    #{ cluster: "liXeePrivate", att: "drawnVAMaxN1", reportable: false, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN1-1", "drawn_v_a_max_n1", "Apparent power max. draw-off n-1 (phase 1)", "VA"] },
    #{ cluster: "liXeePrivate", att: "drawnVAMaxN1P2", reportable: false, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN2-1", "drawn_v_a_max_n1_p2", "Apparent power max. draw-off n-1 (phase 2)", "VA"] },
    #{ cluster: "liXeePrivate", att: "drawnVAMaxN1P3", reportable: false, only_producer: false, phase: "three_phase", mode: "standard", expose: ["numeric", "SMAXSN3-1", "drawn_v_a_max_n1_p3", "Apparent power max. draw-off n-1 (phase 3)", "VA"] },
    #{ cluster: "seMetering", att: "activeRegisterTierDelivered", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["text", "PTEC", "active_register_tier_delivered", "Current pricing period", ()] },
    #{ cluster: "seMetering", att: "currentSummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BASE", "current_summ_delivered", "Base index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier1SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHCJB", "current_tier1_summ_delivered", "BBRHCJB index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier1SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "EJPHN", "current_tier1_summ_delivered", "EJPHN index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier1SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "HCHC", "current_tier1_summ_delivered", "HCHC index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier2SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHPJB", "current_tier2_summ_delivered", "BBRHPJB index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier2SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "EJPHPM", "current_tier2_summ_delivered", "EJPHPM index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier2SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "HCHP", "current_tier2_summ_delivered", "HCHP index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier3SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHCJW", "current_tier3_summ_delivered", "BBRHCJW index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier4SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHPJW", "current_tier4_summ_delivered", "BBRHPJW index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier5SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHCJR", "current_tier5_summ_delivered", "BBRHCJR index", "kWh"] },
    #{ cluster: "seMetering", att: "currentTier6SummDelivered", reportable: true, report: #{ change: 100 }, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "BBRHPJR", "current_tier6_summ_delivered", "BBRHPJR index", "kWh"] },
    #{ cluster: "seMetering", att: "meterSerialNumber", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["text", "ADCO", "meter_serial_number", "Serial Number", ()] },
    #{ cluster: "seMeterIdentification", att: "availablePower", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "ISOUSC", "available_power", "Subscribed intensity level", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "apparentPower", reportable: true, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "PAPP", "apparent_power", "Apparent power", "VA"] },
    #{ cluster: "liXeePrivate", att: "currentTarif", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["text", "OPTARIF", "current_tarif", "Tarif option", ()] },
    #{ cluster: "liXeePrivate", att: "motDEtat", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["text", "MOTDETAT", "MOTDETAT", "Meter Status Word", ()] },
    #{ cluster: "liXeePrivate", att: "scheduleHPHC", reportable: false, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "HHPHC", "schedule_h_p_h_c", "Schedule HPHC", ()] },
    #{ cluster: "liXeePrivate", att: "startNoticeEJP", reportable: true, only_producer: false, phase: "both", mode: "historique", expose: ["numeric", "PEJP", "start_notice_e_j_p", "EJP start notice (30min)", "min"] },
    #{ cluster: "liXeePrivate", att: "tomorrowColor", reportable: true, only_producer: false, phase: "both", mode: "historique", expose: ["text", "DEMAIN", "tomorrow_color", "Tomorrow color", ()] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrent", reportable: true, only_producer: false, phase: "single_phase", mode: "historique", expose: ["numeric", "IINST", "rms_current", "RMS current", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentMax", reportable: false, only_producer: false, phase: "single_phase", mode: "historique", expose: ["numeric", "IMAX", "rms_current_max", "RMS current peak", "A"] },
    #{ cluster: "liXeePrivate", att: "warnDPS", reportable: true, only_producer: false, phase: "single_phase", mode: "historique", expose: ["numeric", "ADPS", "warn_d_p_s", "Subscribed Power Exceeded Warning", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "activePowerMax", reportable: false, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "PMAX", "active_power_max", "Three-phase power peak", "W"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrent", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IINST1", "rms_current", "RMS current (phase 1)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentMax", reportable: false, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IMAX1", "rms_current_max", "RMS current peak (phase 1)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentMaxPhB", reportable: false, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IMAX2", "rms_current_max_ph_b", "RMS current peak (phase 2)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentMaxPhC", reportable: false, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IMAX3", "rms_current_max_ph_c", "RMS current peak (phase 3)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentPhB", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IINST2", "rms_current_ph_b", "RMS current (phase 2)", "A"] },
    #{ cluster: "haElectricalMeasurement", att: "rmsCurrentPhC", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "IINST3", "rms_current_ph_c", "RMS current (phase 3)", "A"] },
    #{ cluster: "liXeePrivate", att: "presencePotential", reportable: false, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "PPOT", "presence_potential", "Presence of potentials", ()] },
    #{ cluster: "liXeePrivate", att: "warnDIR1", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "ADIR1", "warn_d_i_r1", "Over Current Warning (phase 1)", "A"] },
    #{ cluster: "liXeePrivate", att: "warnDIR2", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "ADIR2", "warn_d_i_r2", "Over Current Warning (phase 2)", "A"] },
    #{ cluster: "liXeePrivate", att: "warnDIR3", reportable: true, only_producer: false, phase: "three_phase", mode: "historique", expose: ["numeric", "ADIR3", "warn_d_i_r3", "Over Current Warning (phase 3)", "A"] },
];

// herdsman's `tarifsDef`, in its order (the `tarif` option's values and the switch of `getCurrentConfig`)
const TARIFS = [
    #{ key: "histo_BASE", fname: "Historique - BASE", tarif: "BASE", legacy: true,
       excluded: ["HCHC", "HCHP", "HHPHC", "EJPHN", "EJPHPM", "BBRHCJB", "BBRHPJB", "BBRHCJW", "BBRHPJW", "BBRHCJR", "BBRHPJR", "DEMAIN", "PEJP"] },
    #{ key: "histo_HCHP", fname: "Historique - HCHP", tarif: "HC..", legacy: true,
       excluded: ["BASE", "EJPHN", "EJPHPM", "BBRHCJB", "BBRHPJB", "BBRHCJW", "BBRHPJW", "BBRHCJR", "BBRHPJR", "DEMAIN", "PEJP"] },
    #{ key: "histo_EJP", fname: "Historique - EJP", tarif: "EJP.", legacy: true,
       excluded: ["BASE", "HCHC", "HCHP", "BBRHCJB", "BBRHPJB", "BBRHCJW", "BBRHPJW", "BBRHCJR", "BBRHPJR", "DEMAIN"] },
    #{ key: "histo_BBR", fname: "Historique - BBR", tarif: "BBR", legacy: true,
       excluded: ["BASE", "HCHC", "HCHP", "EJPHN", "EJPHPM", "PEJP"] },
    #{ key: "stand_SEM_WE_LUNDI", fname: "Standard - Sem WE Lundi", tarif: "SEM WE LUNDI", legacy: false,
       excluded: ["EASF07", "EASF08", "EASF09", "EASF10", "EASD02", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_SEM_WE_MERCR", fname: "Standard - Sem WE Mercredi", tarif: "SEM WE MERCREDI", legacy: false,
       excluded: ["EASF07", "EASF08", "EASF09", "EASF10", "EASD02", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_SEM_WE_VENDR", fname: "Standard - Sem WE Vendredi", tarif: "SEM WE VENDREDI", legacy: false,
       excluded: ["EASF07", "EASF08", "EASF09", "EASF10", "EASD02", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_BASE", fname: "Standard - BASE", tarif: "BASE", legacy: false,
       excluded: ["EASF03", "EASF04", "EASF05", "EASF06", "EASF07", "EASF08", "EASF09", "EASF10", "EASD02", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_HPHC", fname: "Standard - Heure Pleine Heure Creuse", tarif: "H PLEINE/CREUSE", legacy: false,
       excluded: ["EASF03", "EASF04", "EASF05", "EASF06", "EASF07", "EASF08", "EASF09", "EASF10", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_H_SUPER_CREUSES", fname: "Standard - Heures Super Creuses", tarif: "H SUPER CREUSES", legacy: false,
       excluded: ["EASF07", "EASF08", "EASF09", "EASF10", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_TEMPO", fname: "Standard - TEMPO", tarif: "TEMPO", legacy: false,
       excluded: ["EASF07", "EASF08", "EASF09", "EASF10", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1", "PPOINTE1"] },
    #{ key: "stand_ZEN_FLEX", fname: "Standard - ZEN Flex", tarif: "ZEN Flex", legacy: false,
       excluded: ["EASF05", "EASF06", "EASF07", "EASF08", "EASF09", "EASF10", "EASD03", "EASD04", "DPM1", "DPM2", "DPM3", "FPM1", "FPM2", "FPM3", "NJOURF", "NJOURF+1", "PJOURF+1"] },
];

// `clustersDef`, in its order (the poll reads the clusters in this order)
const CLUSTERS = ["liXeePrivate", "haElectricalMeasurement", "seMetering", "seMeterIdentification"];

// JavaScript's `\s` (and what `trim()` removes)
const SPACES = " \t\n\u000b\u000c\r\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000\ufeff";

// `at.split(/(?=[A-Z])/).join("_").toLowerCase()`
fn snake(at) {
    let out = "";
    for c in at.chars() {
        if c >= 'A' && c <= 'Z' && out != "" { out += "_"; }
        out += c;
    }
    out.to_lower()
}

// `Number(v)`, NaN for a missing value
fn num(v) { if v == () { js_number("x") } else { js_number(v) } }

fn kwh_precision(options) {
    let p = options.kWh_precision;
    if js_truthy(p) { p } else { 2 }
}

// lixee_private_fz's clean-up of a value: a buffer becomes its text, a text loses its NUL
// characters, its runs of white space become one space and it is trimmed
fn clean(val) {
    if type_of(val) == "map" && "type" in val && "data" in val && val.type == "Buffer" { val = val.data; }
    if type_of(val) == "array" || type_of(val) == "blob" { val = buffer::from(val).to_utf8(); }
    if type_of(val) != "string" { return val; }
    let out = "";
    let space = false;
    for c in val.chars() {
        if c == '\u0000' { continue; }
        if global::SPACES.contains(c) {
            space = true;
        } else {
            if space && out != "" { out += " "; }
            space = false;
            out += c;
        }
    }
    out
}

// getConfig(targetOption, bitLinkyMode, valueTrue, valueFalse)
fn linky_config(options, option, linky_mode, bit, value_true, value_false) {
    let value = options[option];
    if value != () && value != "auto" {
        if value == "true" || value == "false" { return value == "true"; }
        return value;
    }
    if linky_mode == () {
        log_warning(`Was not able to detect the Linky's ${option}. Defaulting to ${value_false}. Error: TypeError: Cannot read properties of undefined (reading 'raiseError')`);
        return value_false;
    }
    if ((js_int(linky_mode) >> bit) & 1) == 1 { value_true } else { value_false }
}

// The tariff getCurrentConfig filters by: the option's, else the cached `currentTarif`
fn current_tarif(options, endpoint) {
    let option = options.tarif;
    if option != () && option != "auto" {
        for t in global::TARIFS {
            if t.fname == option { return t.tarif; }
        }
        throw "TypeError: Cannot read properties of undefined (reading '1')";
    }
    let value = if endpoint == () { () } else { cluster_attribute_value(endpoint, "liXeePrivate", "currentTarif") };
    if value == () {
        log_warning("Not able to detect the current tarif. Not filtering any expose...");
        return "";
    }
    clean(value)
}

// The names herdsman's tariff switch excludes. Its cases compare the tariff with
// `linkyMode === legacy && tarif`: the BBR case (`.. && currentTarf && currentTarf.startsWith("BBR")`)
// is a boolean for a tariff, so it matches only a historique meter whose tariff is unknown
fn tarif_excluded(mode, tarif) {
    for t in global::TARIFS {
        let hit = if t.key == "histo_BBR" {
            mode == "historique" && !js_truthy(tarif)
        } else if t.legacy {
            mode == "historique" && tarif == t.tarif
        } else {
            mode == "standard" && tarif == t.tarif
        };
        if hit { return t.excluded; }
    }
    []
}

// getCurrentConfig(device, options): the rows of DATA this meter has
fn current_config(device, options) {
    let endpoint = device.get_endpoint(1);
    let linky_mode = if endpoint == () { () } else { cluster_attribute_value(endpoint, "liXeePrivate", "linkyMode") };
    let mode = linky_config(options, "linky_mode", linky_mode, 0, "standard", "historique");
    let phase = linky_config(options, "energy_phase", linky_mode, 1, "three_phase", "single_phase");
    // in historique a meter can't produce
    let production = if mode == "standard" { linky_config(options, "production", linky_mode, 2, true, false) } else { false };
    let recent = num(device.app_version) > 15;
    let rows = [];
    for data in global::DATA {
        let row = data;
        if row.mode != mode || (row.phase != phase && row.phase != "both") || !(production || !row.only_producer) { continue; }
        // recent firmwares report tariffPeriod instead of the polled currentPrice and activeRegisterTierDelivered
        if recent && (row.att == "currentPrice" || row.att == "activeRegisterTierDelivered") {
            row.cluster = "liXeePrivate";
            row.att = "tariffPeriod";
            row.reportable = true;
            row.report = #{ min: 0, max: 3600, change: 0 };
        }
        rows.push(row);
    }
    let tarif = current_tarif(options, endpoint);
    log_debug(`zlinky config: mode=${mode}, phases=${phase}, production=${production}, tariff=${js_text(tarif)}`);
    let excluded = tarif_excluded(mode, tarif);
    rows = rows.filter(|r| !excluded.contains(r.expose[1]));
    let whitelist = options.tic_command_whitelist;
    if js_truthy(whitelist) {
        let commands = whitelist.to_upper();
        if commands != "ALL" {
            let names = [];
            for name in commands.split(",") {
                name.trim();
                names.push(name);
            }
            rows = rows.filter(|r| names.contains(r.expose[1]));
        }
    }
    rows
}

fn expose_of(row) {
    let x = row.expose;
    let expose = if x[0] == "numeric" { e::numeric(x[1], access::STATE) } else { e::text(x[1], access::STATE) };
    expose = expose.with_label(x[1]).with_property(x[2]);
    if x[3] != () { expose = expose.with_description(x[3]); }
    if x[4] != () { expose = expose.with_unit(x[4]); }
    expose
}

fn reported(endpoint, cluster, attribute) {
    for r in endpoint.configured_reportings {
        if r.cluster == cluster && r.attribute == attribute { return true; }
    }
    false
}

// configure after the reads: the reportings of another configuration are switched off, then
// the current configuration's are set up (each group with Promise.allSettled: every request
// is sent, the first failure fails configure)
fn configure_reportings(meta) {
    let endpoint = meta.device.get_endpoint(1);
    let subscribe = current_config(meta.device, #{}).filter(|r| r.reportable);
    let off = [];
    for r in endpoint.configured_reportings {
        let wanted = false;
        for s in subscribe {
            if s.cluster == r.cluster && s.att == r.attribute { wanted = true; break; }
        }
        if !wanted {
            off.push(zcl::report(r.cluster, r.attribute, r.min, 65535, r.change, #{ endpoint: 1, manufacturer_code: () }));
        }
    }
    let on = [];
    for s in subscribe {
        let params = #{ min: 60, max: 900, change: 1 };
        if s.report != () { params += s.report; }
        on.push(zcl::report(s.cluster, s.att, params.min, params.max, params.change, #{ endpoint: 1, manufacturer_code: () }));
    }
    [zcl::all_settled(off), zcl::all_settled(on)]
}

// The poll: the attributes of the current configuration without a configured reporting, by
// cluster, `measurement_poll_chunk` at a time
fn poll_reads(meta) {
    let options = meta.options;
    let chunk = if js_truthy(options.measurement_poll_chunk) { options.measurement_poll_chunk } else { 2 };
    assert_number(chunk);
    let endpoint = meta.device.get_endpoint(1);
    let rows = current_config(meta.device, options);
    if endpoint == () { throw "TypeError: Cannot read properties of undefined (reading 'configuredReportings')"; }
    rows = rows.filter(|r| !reported(endpoint, r.cluster, r.att));
    let step = js_number(chunk);
    let actions = [];
    for cluster in global::CLUSTERS {
        let targ = [];
        for r in rows {
            if r.cluster == cluster { targ.push(r.att); }
        }
        if targ.is_empty() { continue; }
        log_debug(`Poll: trying to read from ${cluster}: ${join(targ, ",")}`);
        // targ.slice(i, i + chunk) for i += chunk (a chunk below 1 would never end in herdsman)
        let i = 0.0;
        while step > 0.0 && i < targ.len() {
            let from = i.floor().to_int();
            let to = math_min([(i + step).floor().to_int(), targ.len()]);
            actions.push(zcl::attempt([zcl::read(cluster, targ.extract(from, to - from), #{ endpoint: 1, manufacturer_code: () })],
                [zcl::warn("Failed to read Zigbee attributes during poll. If you see many of these messages, try reducing 'Measurement poll chunk'. {error}")]));
            i += step;
        }
    }
    actions
}

fn startup_read(text) {
    zcl::attempt([zcl::read("liXeePrivate", ["linkyMode", "currentTarif"], #{ endpoint: 1, manufacturer_code: () })],
        [zcl::warn(text + " {error}")])
}

// fzLocal.lixee_metering
fn fz_metering() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let elements = ["currentSummDelivered", "currentSummReceived", "activeRegisterTierDelivered", "currentTier1SummDelivered",
            "currentTier2SummDelivered", "currentTier3SummDelivered", "currentTier4SummDelivered", "currentTier5SummDelivered",
            "currentTier6SummDelivered", "currentTier7SummDelivered", "currentTier8SummDelivered", "currentTier9SummDelivered",
            "currentTier10SummDelivered", "siteId", "meterSerialNumber"];
        let precision = kwh_precision(meta.options);
        let result = #{};
        for at in elements {
            let val = msg.data[at];
            if val == () { continue; }
            let key = snake(at);
            result[key] = val;
            if at == "meterSerialNumber" || at == "siteId" {
                if type_of(val) == "array" || type_of(val) == "blob" { result[key] = buffer::from(val).to_utf8(); }
            } else if at.starts_with("current") {
                // Wh to kWh
                result[key] = precision_round(num(val) / 1000.0, precision);
            }
        }
        let total = result.current_summ_delivered;
        let tier1 = result.current_tier1_summ_delivered;
        let tier2 = result.current_tier2_summ_delivered;
        if total != () && num(total) == 0.0 && (num(tier1) > 0.0 || num(tier2) > 0.0) {
            result.current_summ_delivered = num(tier1) + num(tier2);
        }
        result
    } }
}

// fzLocal.lixee_ha_electrical_measurement
fn fz_electrical_measurement() {
    #{ cluster: "haElectricalMeasurement", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let elements = ["totalReactivePower", "totalApparentPower", "rmsVoltage", "rmsCurrent", "rmsCurrentMax", "activePower",
            "activePowerMax", "reactivePower", "apparentPower", "averageRmsVoltageMeasPeriod", "rmsVoltagePhB", "rmsCurrentPhB",
            "rmsCurrentMaxPhB", "activePowerPhB", "reactivePowerPhB", "activePowerMaxPhB", "apparentPowerPhB",
            "averageRmsVoltageMeasurePeriodPhB", "rmsVoltagePhC", "rmsCurrentPhC", "rmsCurrentMaxPhC", "activePowerMaxPhC",
            "reactivePowerPhC", "apparentPowerPhC", "averageRmsVoltageMeasPeriodPhC"];
        let result = #{};
        for at in elements {
            let val = msg.data[at];
            if val != () { result[snake(at)] = val; }
        }
        result
    } }
}

fn choose(value, names) { names.get(value) }

// the statusRegister's breakout (a text of hex digits)
fn status_register(val) {
    let v = js_int(js_number("0x" + js_text(val)));
    let out = #{};
    out.contact_sec = if (v & 1) == 1 { "ouvert" } else { "ferme" };
    let cut = choose((v >> 1) & 7, ["ferme", "surpuissance", "surtension", "delestage", "ordre_CPL_Euridis", "surchauffe_surcourant", "surchauffe_simple"]);
    if cut != () { out.organe_coupure = cut; }
    out.cache_borne_dist = if ((v >> 4) & 1) == 0 { "ferme" } else { "ouvert" };
    out.surtension_phase = (v >> 6) & 1;
    out.depassement_ref_pow = (v >> 7) & 1;
    out.producteur = (v >> 8) & 1;
    out.sens_energie_active = if ((v >> 9) & 1) == 0 { "positive" } else { "negative" };
    out.tarif_four = `index_${((v >> 10) & 15) + 1}`;
    out.tarif_dist = `index_${((v >> 14) & 3) + 1}`;
    out.horloge = if ((v >> 16) & 1) == 0 { "correcte" } else { "degradee" };
    out.type_tic = if ((v >> 17) & 1) == 0 { "historique" } else { "standard" };
    let euridis = choose((v >> 19) & 3, ["desactivee", "activee sans securite", (), "activee avec securite"]);
    if euridis != () { out.comm_euridis = euridis; }
    let cpl = choose((v >> 21) & 3, ["nouveau_deverrouille", "nouveau_verrouille", "enregistre"]);
    if cpl != () { out.etat_cpl = cpl; }
    out.sync_cpl = if ((v >> 23) & 1) == 0 { "non_synchronise" } else { "synchronise" };
    let colors = ["UNDEF", "BLEU", "BLANC", "ROUGE"];
    out.tempo_jour = colors[(v >> 24) & 3];
    out.tempo_demain = colors[(v >> 26) & 3];
    let peaks = ["AUCUN", "PM1", "PM2", "PM3"];
    out.preavis_pointe_mobile = peaks[(v >> 28) & 3];
    out.pointe_mobile = peaks[(v >> 30) & 3];
    out
}

// fzLocal.lixee_private_fz
fn fz_private() {
    #{ cluster: "liXeePrivate", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
        let elements = ["currentTarif", "tomorrowColor", "scheduleHPHC", "presencePotential", "startNoticeEJP", "warnDPS",
            "warnDIR1", "warnDIR2", "warnDIR3", "motDEtat", "tariffPeriod", "currentPrice", "currentIndexTarif", "currentDate",
            "activeEnergyOutD01", "activeEnergyOutD02", "activeEnergyOutD03", "activeEnergyOutD04", "injectedVA",
            "injectedVAMaxN", "injectedVAMaxN1", "injectedActiveLoadN", "injectedActiveLoadN1", "drawnVAMaxN1",
            "drawnVAMaxN1P2", "drawnVAMaxN1P3", "message1", "message2", "statusRegister", "startMobilePoint1",
            "stopMobilePoint1", "startMobilePoint2", "stopMobilePoint2", "startMobilePoint3", "stopMobilePoint3", "relais",
            "daysNumberCurrentCalendar", "daysNumberNextCalendar", "daysProfileCurrentCalendar", "daysProfileNextCalendar"];
        let precision = kwh_precision(meta.options);
        assert_number(precision);
        let result = #{};
        for at in elements {
            let val = msg.data[at];
            if val == () { continue; }
            let key = snake(at);
            val = clean(val);
            if at == "tariffPeriod" {
                // stored twice: for a meter in standard mode and for one in historique
                result.current_price = val;
                result.active_register_tier_delivered = val;
            } else if at.starts_with("activeEnergyOutD") {
                // Wh to kWh
                val = precision_round(js_parse_int(val) / 1000.0, precision);
            } else if at == "relais" {
                // the bits of 8 virtual dry contacts: 0 open, 1 closed
                let bits = js_int(js_parse_int(val));
                let breakout = #{};
                for i in 0..8 { breakout[`${key}${i + 1}`] = (bits >> i) & 1; }
                result[`${key}_breakout`] = breakout;
            } else if at == "statusRegister" {
                result[`${key}_breakout`] = status_register(val);
            }
            result[key] = val;
        }
        result
    } }
}

// zigbee2mqtt computes the exposes each time it publishes them; they change with these two
fn exposes_follow(msg, meta) {
    let changed = false;
    for at in ["linkyMode", "currentTarif"] {
        let value = msg.data[at];
        if value == () { continue; }
        if at == "currentTarif" { value = clean(value); }
        let key = "zlinky_" + at;
        if store_get(meta, key) != value {
            store_put(meta, key, value);
            changed = true;
        }
    }
    if changed { [zcl::exposes_changed()] } else { [] }
}

device(#{
    zigbee_model: ["ZLinky_TIC", "ZLinky_TIC\u0000"],
    model: "ZLinky_TIC",
    vendor: "LiXee",
    description: "Lixee ZLinky",
    version: "0.0.1",
    ota: true,

    from_zigbee: [fz_metering(), fz::meter_identification(), fz_electrical_measurement(), fz_private()],

    exposes: |device, options| {
        if is_dummy_device(device) {
            // every expose, once per property (docs generation)
            let seen = [];
            let exposes = [];
            for row in global::DATA {
                if seen.contains(row.expose[2]) { continue; }
                seen.push(row.expose[2]);
                exposes.push(expose_of(row));
            }
            return exposes;
        }
        current_config(device, options).map(|row| expose_of(row))
    },

    options: [
        e::enum_("linky_mode", access::SET, ["auto", "historique", "standard"]).with_description("Counter with TIC in mode standard or historique. May require restart (default: auto)"),
        e::enum_("energy_phase", access::SET, ["auto", "single_phase", "three_phase"]).with_description("Power with single or three phase. May require restart (default: auto)"),
        e::enum_("production", access::SET, ["auto", "true", "false"]).with_description("If you produce energy back to the grid (works ONLY when linky_mode: standard, default: auto)"),
        e::enum_("tarif", access::SET, ["Historique - BASE", "Historique - HCHP", "Historique - EJP", "Historique - BBR", "Standard - Sem WE Lundi", "Standard - Sem WE Mercredi", "Standard - Sem WE Vendredi", "Standard - BASE", "Standard - Heure Pleine Heure Creuse", "Standard - Heures Super Creuses", "Standard - TEMPO", "Standard - ZEN Flex", "auto"]).with_description("Overrides the automatic current tarif. This option will exclude unnecessary attributes. Open an issue to support more of them. Default: auto"),
        e::numeric("kWh_precision", access::SET).with_label("KWh precision").with_description("Number of digits after decimal point for kWh, takes into effect on next report of device. Default: 2").with_value_min(0).with_value_max(3),
        e::numeric("measurement_poll_chunk", access::SET).with_description("Number of attributes requested from the ZLinky in each poll to reduce Zigbee network load. Requesting too many at once may exceed the device's limit and cause read errors. Requires Z2M restart. Default: 2.").with_value_min(1),
        e::text("tic_command_whitelist", access::SET).with_description("Comma-separated list of TIC commands to expose. Requires Z2M restart. Default: all"),
    ],

    extend: [
        custom_cluster("liXeePrivate", 65382, #{ "currentTarif": #{ id: 0, type: 66, write: true }, "tomorrowColor": #{ id: 1, type: 66, write: true }, "scheduleHPHC": #{ id: 2, type: 32, write: true, max: 255 }, "presencePotential": #{ id: 3, type: 32, write: true, max: 255 }, "startNoticeEJP": #{ id: 4, type: 32, write: true, max: 255 }, "warnDPS": #{ id: 5, type: 33, write: true, max: 65535 }, "warnDIR1": #{ id: 6, type: 33, write: true, max: 65535 }, "warnDIR2": #{ id: 7, type: 33, write: true, max: 65535 }, "warnDIR3": #{ id: 8, type: 33, write: true, max: 65535 }, "motDEtat": #{ id: 9, type: 66, write: true }, "tariffPeriod": #{ id: 16, type: 66, write: true }, "currentPrice": #{ id: 512, type: 66, write: true }, "currentIndexTarif": #{ id: 513, type: 32, write: true, max: 255 }, "currentDate": #{ id: 514, type: 66, write: true }, "activeEnergyOutD01": #{ id: 515, type: 35, write: true, max: 4294967295 }, "activeEnergyOutD02": #{ id: 516, type: 35, write: true, max: 4294967295 }, "activeEnergyOutD03": #{ id: 517, type: 35, write: true, max: 4294967295 }, "activeEnergyOutD04": #{ id: 518, type: 35, write: true, max: 4294967295 }, "injectedVA": #{ id: 519, type: 33, write: true, max: 65535 }, "injectedVAMaxN": #{ id: 520, type: 41, write: true, min: -32768 }, "injectedVAMaxN1": #{ id: 521, type: 41, write: true, min: -32768 }, "injectedActiveLoadN": #{ id: 528, type: 41, write: true, min: -32768 }, "injectedActiveLoadN1": #{ id: 529, type: 41, write: true, min: -32768 }, "drawnVAMaxN1": #{ id: 530, type: 41, write: true, min: -32768 }, "drawnVAMaxN1P2": #{ id: 531, type: 41, write: true, min: -32768 }, "drawnVAMaxN1P3": #{ id: 532, type: 41, write: true, min: -32768 }, "message1": #{ id: 533, type: 66, write: true }, "message2": #{ id: 534, type: 66, write: true }, "statusRegister": #{ id: 535, type: 65, write: true }, "startMobilePoint1": #{ id: 536, type: 32, write: true, max: 255 }, "stopMobilePoint1": #{ id: 537, type: 32, write: true, max: 255 }, "startMobilePoint2": #{ id: 544, type: 32, write: true, max: 255 }, "stopMobilePoint2": #{ id: 545, type: 32, write: true, max: 255 }, "startMobilePoint3": #{ id: 546, type: 32, write: true, max: 255 }, "stopMobilePoint3": #{ id: 547, type: 32, write: true, max: 255 }, "relais": #{ id: 548, type: 33, write: true, max: 65535 }, "daysNumberCurrentCalendar": #{ id: 549, type: 32, write: true, max: 255 }, "daysNumberNextCalendar": #{ id: 550, type: 32, write: true, max: 255 }, "daysProfileCurrentCalendar": #{ id: 551, type: 67, write: true }, "daysProfileNextCalendar": #{ id: 552, type: 67, write: true }, "linkyMode": #{ id: 768, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4151 }),
        extend(#{
            options: [e::measurement_poll_interval().with_description("Some attributes do not support reporting and are polled instead. The default poll interval for these is 600 seconds. Set to -1 to disable polling. Polled attributes are those marked as read-only at https://github.com/fairecasoimeme/Zlinky_TIC/")],
            poll: #{ interval: 600, option: "measurement_poll_interval", actions: [zcl::computed(|meta| poll_reads(meta))] },
            // readAttributesOnStartup
            on_event: [#{ events: ["start"], actions: [startup_read("Failed to read Zigbee attributes during startup:")] }],
            responders: [#{ cluster: "liXeePrivate", types: ["attributeReport", "readResponse"], respond: |msg, meta| exposes_follow(msg, meta) }],
        }),
    ],

    configure: [
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::bind("seMeterIdentification", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("liXeePrivate", #{ endpoint: 1 }),
        // https://github.com/Koenkk/zigbee2mqtt/issues/11674
        startup_read("Failed to read Zigbee attributes during configure:"),
        zcl::computed(|meta| configure_reportings(meta)),
    ],
});
