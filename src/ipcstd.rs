use eframe::emath::Float;
use strum::{
    VariantArray,
    FromRepr,
    AsRefStr
    };

enum RoundOffFactor {
    OneDecimal,
    TwoDecimal,
    TwoDecimalEven
}

#[derive(Default, Debug, VariantArray, FromRepr, PartialEq, AsRefStr)]
pub enum PackageType {
    #[default]
    ChipRes,
    ChipCap,
    ChipInd,
    ChipFer,
    QFN,
    QFP,
    BGA,
    PLCC,
}

#[derive(Default)]
pub struct Package{
    pub package_type: PackageType,
    pub dimensions: JEDECDims,
    pub num_pins: i16,
}

#[derive(Default)]
pub struct JEDECDims{
    
    //Major dimensions
    pub d_pin_pin_length: f32,
    pub capital_e_pin_pin_width: f32,
    pub a_height: f32,
    
    //pin dimensions
    pub l_pin_foot_length: f32,
    pub e_pitch: f32,
    pub b_pin_width: f32,

    //Thermal Pad dimensions
    pub has_e_pad: bool,
    pub p_pad_leng: f32,
    pub p1_pad_width: f32,

    // Additional Dimensions
    // d1_innder_width: f32,
    // e1_inner_width: f32,
    // l1_pin_length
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

pub struct Dimension {
    pub min: f32,
    pub nom: f32,
    pub max: f32
}

impl Dimension {
    pub fn new_from_tolerance(nominal: f32, tolerance: f32) -> Self{
        return Dimension{min: nominal-tolerance, nom: nominal, max: nominal+tolerance }
    }
    pub fn new_from_min_max(min: f32, max: f32) -> Self{
        return Dimension{min: min, nom: min+(max-min)/2.0, max: max }
    }
    pub fn new(minimum: f32, nominal: f32,maximum: f32) -> Self{
        return Dimension{min: minimum, nom: nominal, max: maximum }
    }
    pub fn get_tolerance(&self) -> f32{
        return self.max-self.min;
    }
}
struct FootprintPrimitive{
    max_outer_z: f32,
    min_inner_g: f32,
    max_pad_width_x:f32,
    courtyard: f32
}

struct PartDimensions{
    leg_width: Dimension,
    leg_pitch: Dimension,
    leg_length: Dimension,
    chip_thickness: Dimension,
    chip_x: Dimension,
    chip_height_from_board: Dimension,
    leg_outer_x: Dimension,
    chip_y: Option<Dimension>,
    leg_outer_y: Option<Dimension>,   
}

#[inline(always)]
fn to_mm(hundreths: i8)->f32{
    return (hundreths as f32)/100.0;
}

fn outer_dimension_z(outer_lead_dim: &Dimension, toe_fillet: f32) -> f32{
    let c = outer_lead_dim.get_tolerance();
    //.1mm is assumed fabrication tolerance .05mm is assumed assembly placement tolerance
    return outer_lead_dim.min+2.0*toe_fillet+(c*c + 0.1*0.1 + 0.05*0.05).sqrt()
}
    
fn inner_dimension_g(outer_lead_dim: &Dimension, heel_fillet: f32, lead_foot_length_dim: Dimension) -> f32{
    let c = ((outer_lead_dim.max-outer_lead_dim.min).powf(2.0)+2.0*(lead_foot_length_dim.max-lead_foot_length_dim.min).powf(2.0)).sqrt();
    let s_max =outer_lead_dim.min-2.0*lead_foot_length_dim.max+c; 
    //.1mm is assumed fabrication tolerance .05mm is assumed assembly placement tolerance
    return s_max-2.0*heel_fillet-(c*c + 0.1*0.1 + 0.05*00.5).sqrt()
}

fn width_dimension_x(lead_width_dim: &Dimension, side_fillet: f32) -> f32{
    let c = lead_width_dim.get_tolerance();
    //.1mm is assumed fabrication tolerance .05mm is assumed assembly placement tolerance
    return lead_width_dim.min+2.0*side_fillet+(c*c + 0.1*0.1 + 0.05*0.05).sqrt()
}

// use math::round;

fn apply_rounding(dim: f32, method: RoundOffFactor) -> f32{
        match method {
            RoundOffFactor::OneDecimal=> return (dim*10.0).round()/10.0,
            RoundOffFactor::TwoDecimal=> return (dim*100.0).round()/100.0,
            RoundOffFactor::TwoDecimalEven=> {
                let mut rounded = (dim*100.0).round();
                if !(rounded % 2.0 == 0.0){ rounded+=1.0;};
                return rounded/100.0;
            }
        }
    }

fn get_pad_dimensions(table: FootprintParams, dims: PartDimensions, primitive_out: &mut FootprintPrimitive){
    primitive_out.max_outer_z = apply_rounding(outer_dimension_z(&dims.leg_outer_x, to_mm(table.toe_fillet)), table.toe_round_off);
    primitive_out.min_inner_g = apply_rounding(inner_dimension_g(&dims.leg_outer_x, to_mm(table.heel_fillet), dims.leg_length), table.heel_round_off);
    primitive_out.max_pad_width_x = apply_rounding(outer_dimension_z(&dims.leg_width, to_mm(table.side_fillet)), table.side_round_off);

}
