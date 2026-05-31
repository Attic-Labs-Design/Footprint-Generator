pub mod ipcstd {
    
    enum RoundOffFactor {
        OneDecimal,
        TwoDecimal,
        TwoDecimalEven
    }
    struct FootprintParams{
        toe_fillet:         i8,
        toe_round_off:      RoundOffFactor,
        heel_fillet:        i8,
        heel_round_off:     RoundOffFactor,
        side_fillet:        i8,
        side_round_off:     RoundOffFactor,
        courtyard_excess:   u8,
    }

    struct FootprintParamsLUT{
        density_a: FootprintParams,
        density_b: FootprintParams,
        density_c: FootprintParams,

    }

    /*
    Flat Ribbon L and Gull-Wing Leads (greater than 0.625 mm pitch) (unit: 0.01 mm)
    ie QFN, SMT DIP, etc.
    */

    const GULLWING_PARAMS_WIDE_PITCH_A: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        45,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const GULLWING_PARAMS_WIDE_PITCH_B: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        3,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const GULLWING_PARAMS_WIDE_PITCH_C: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        3,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    /**
     * this constant needs a an extra check of granularity for if the Smin is less than or equal to Amax, then the heel fillets change
     */
    const GULLWING_PARAMS_WIDE_PITCH: FootprintParamsLUT = FootprintParamsLUT{
        density_a: GULLWING_PARAMS_WIDE_PITCH_A,
        density_b: GULLWING_PARAMS_WIDE_PITCH_B,
        density_c: GULLWING_PARAMS_WIDE_PITCH_C,
    };

    
    /*
    Flat Ribbon L and Gull-Wing Leads (less than or equal to 0.625 mm pitch) (unit: 0.01 mm)
    ie QFP, SMT DIP, etc.
    */

    const GULLWING_PARAMS_NARROW_PITCH_A: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        45,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const GULLWING_PARAMS_NARROW_PITCH_B: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        -2,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const GULLWING_PARAMS_NARROW_PITCH_C: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    /**
     * this constant needs a an extra check of granularity for if the Smin is less than or equal to Amax, then the heel fillets change
     */
    const GULLWING_PARAMS_NARROW_PITCH: FootprintParamsLUT = FootprintParamsLUT{
        density_a: GULLWING_PARAMS_WIDE_PITCH_A,
        density_b: GULLWING_PARAMS_WIDE_PITCH_B,
        density_c: GULLWING_PARAMS_WIDE_PITCH_C,
    };

    
    /*
    J leads (unit: 0.01 mm)
    ie PLCC.
    */

    const J_LEAD_A: FootprintParams = FootprintParams{
        toe_fillet:         -10,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        55,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const J_LEAD_B: FootprintParams = FootprintParams{
        toe_fillet:         -20,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        3,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const J_LEAD_C: FootprintParams = FootprintParams{
        toe_fillet:         -30,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        15,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    const J_LEAD: FootprintParamsLUT = FootprintParamsLUT{
        density_a: J_LEAD_A,
        density_b: J_LEAD_B,
        density_c: J_LEAD_C,
    };


    /*
    Cylindrical End Cap (unit: 0.01 mm)
    ie MELF
    */

    const MELF_A: FootprintParams = FootprintParams{
        toe_fillet:         60,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        20,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        10,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   50,
    };

    const MELF_B: FootprintParams = FootprintParams{
        toe_fillet:         40,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        10,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   25,
    };

    const MELF_C: FootprintParams = FootprintParams{
        toe_fillet:         20,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        2,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   10,
    };

    const MELF: FootprintParamsLUT = FootprintParamsLUT{
        density_a: MELF_A,
        density_b: MELF_B,
        density_c: MELF_C,
    };

    
    /*
    Bottom Only Terminations (unit: 0.01 mm)
    ie BGA
    */

    const BOTTOM_ONLY_A: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        45,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        8,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const BOTTOM_ONLY_B: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        3,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const BOTTOM_ONLY_C: FootprintParams = FootprintParams{
        toe_fillet:         15,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        25,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    const BOTTOM_ONLY: FootprintParamsLUT = FootprintParamsLUT{
        density_a: BOTTOM_ONLY_A,
        density_b: BOTTOM_ONLY_B,
        density_c: BOTTOM_ONLY_C,
    };

    
    
    /*
    Castillated (unit: 0.01 mm)
    ie CLCC/LCCC
    */

    const CASTILLATED_A: FootprintParams = FootprintParams{
        toe_fillet:         65,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        45,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const CASTILLATED_B: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        -5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const CASTILLATED_C: FootprintParams = FootprintParams{
        toe_fillet:         45,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        25,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        -15,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    const CASTILLATED: FootprintParamsLUT = FootprintParamsLUT{
        density_a: CASTILLATED_A,
        density_b: CASTILLATED_B,
        density_c: CASTILLATED_C,
    };
    

    /*
    Rectangular or Square-End Components (Capacitors and Resistors) Equal to or Larger than 1608 (0603) (unit: 0.01 mm)
    */

    const LARGE_CHIP_A: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   50,
    };

    const LARGE_CHIP_B: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        0,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   25,
    };

    const LARGE_CHIP_C: FootprintParams = FootprintParams{
        toe_fillet:         15,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        -5,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   10,
    };

    const LARGE_CHIP: FootprintParamsLUT = FootprintParamsLUT{
        density_a: LARGE_CHIP_A,
        density_b: LARGE_CHIP_B,
        density_c: LARGE_CHIP_C,
    };


    /*
    Rectangular or Square-End Components (Capacitors and Resistors) Smaller than than 1608 (0603) (unit: 0.01 mm)
    */

    const SMALL_CHIP_A: FootprintParams = FootprintParams{
        toe_fillet:         25,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   20,
    };

    const SMALL_CHIP_B: FootprintParams = FootprintParams{
        toe_fillet:         10,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        0,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   15,
    };

    const SMALL_CHIP_C: FootprintParams = FootprintParams{
        toe_fillet:         0,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        -5,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        0,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    const SMALL_CHIP: FootprintParamsLUT = FootprintParamsLUT{
        density_a: SMALL_CHIP_A,
        density_b: SMALL_CHIP_B,
        density_c: SMALL_CHIP_C,
    };


    /*
    Butt Joint (unit: 0.01 mm)
    The only thing i can find about this is a samtec article that hardly says anything lol https://static.samtec.com/processing/smthb/leadconfig.html
    */

    const BUTT_A: FootprintParams = FootprintParams{
        toe_fillet:         100,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        100,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        30,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   150,
    };

    const BUTT_B: FootprintParams = FootprintParams{
        toe_fillet:         80,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        80,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        20,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   80,
    };

    const BUTT_C: FootprintParams = FootprintParams{
        toe_fillet:         60,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        60,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        10,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   20,
    };

    const BUTT: FootprintParamsLUT = FootprintParamsLUT{
        density_a: BUTT_A,
        density_b: BUTT_B,
        density_c: BUTT_C,
    };


    /*
    Flat Lug Leads (unit: 0.01 mm)
    ie: SODFL?
    */

    const FLAT_LUG_A: FootprintParams = FootprintParams{
        toe_fillet:         55,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        45,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        5,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const FLAT_LUG_B: FootprintParams = FootprintParams{
        toe_fillet:         35,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        35,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const FLAT_LUG_C: FootprintParams = FootprintParams{
        toe_fillet:         15,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        25,
        heel_round_off:     RoundOffFactor::OneDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    const FLAT_LUG: FootprintParamsLUT = FootprintParamsLUT{
        density_a: FLAT_LUG_A,
        density_b: FLAT_LUG_B,
        density_c: FLAT_LUG_C,
    };

    
    /*
    Inward Flat Ribbon L and Gull-Wing Leads (Tantalum Capacitors) (unit: 0.01 mm)
    ie: SODFL?
    */

    const INWARD_GULLWING_A: FootprintParams = FootprintParams{
        toe_fillet:         25,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        80,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        1,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   50,
    };

    const INWARD_GULLWING_B: FootprintParams = FootprintParams{
        toe_fillet:         15,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        50,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        -5,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   25,
    };

    const INWARD_GULLWING_C: FootprintParams = FootprintParams{
        toe_fillet:         7,
        toe_round_off:      RoundOffFactor::TwoDecimalEven,
        heel_fillet:        20,
        heel_round_off:     RoundOffFactor::TwoDecimalEven,
        side_fillet:        -10,
        side_round_off:     RoundOffFactor::OneDecimal,
        courtyard_excess:   10,
    };

    const INWARD_GULLWING: FootprintParamsLUT = FootprintParamsLUT{
        density_a: INWARD_GULLWING_A,
        density_b: INWARD_GULLWING_B,
        density_c: INWARD_GULLWING_C,
    };


    /*
    Small Outline (SO) (unit: 0.01 mm)
    ie: SOIC
    */

    const SMALL_OUTLINE_A: FootprintParams = FootprintParams{
        toe_fillet:         40,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const SMALL_OUTLINE_B: FootprintParams = FootprintParams{
        toe_fillet:         30,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const SMALL_OUTLINE_C: FootprintParams = FootprintParams{
        toe_fillet:         20,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    /*Per Standard note: With a thermal tab the heel can usually be increased to as much as 0.1 mm. */
    const SMALL_OUTLINE: FootprintParamsLUT = FootprintParamsLUT{
        density_a: SMALL_OUTLINE_A,
        density_b: SMALL_OUTLINE_B,
        density_c: SMALL_OUTLINE_C,
    };


    /*
    Flat, No Lead (unit: 0.01 mm)
    ie: QFN
    */

    const FLAT_NO_LEAD_A: FootprintParams = FootprintParams{
        toe_fillet:         40,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   50,
    };

    const FLAT_NO_LEAD_B: FootprintParams = FootprintParams{
        toe_fillet:         30,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   25,
    };

    const FLAT_NO_LEAD_C: FootprintParams = FootprintParams{
        toe_fillet:         20,
        toe_round_off:      RoundOffFactor::TwoDecimal,
        heel_fillet:        0,
        heel_round_off:     RoundOffFactor::TwoDecimal,
        side_fillet:        -4,
        side_round_off:     RoundOffFactor::TwoDecimal,
        courtyard_excess:   10,
    };

    /*Per Standard note: With a thermal tab the heel can usually be increased to as much as 0.1 mm. */
    const FLAT_NO_LEAD: FootprintParamsLUT = FootprintParamsLUT{
        density_a: FLAT_NO_LEAD_A,
        density_b: FLAT_NO_LEAD_B,
        density_c: FLAT_NO_LEAD_C,
    };
}