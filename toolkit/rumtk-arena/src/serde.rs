/*
 *     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 *     This toolkit aims to be reliable, simple, performant, and standards compliant.
 *     Copyright (C) 2026  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 *     Copyright (C) 2026  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 *     This program is free software: you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License
 *     along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

pub use serde;
pub use serde::{
    de::Error as RUMDeJsonError,
    de::Visitor as RUMDeJsonVisitor,
    ser::Error as RUMSerJsonError,
    ser::SerializeMap as RUMSerJsonSerializeMap,
    ser::SerializeSeq as RUMSerJsonSerializeSequence,
    ser::SerializeStruct as RUMSerJsonSerializeStruct,
    Deserialize as RUMDeJson,
    Deserializer as RUMJsonDeserializer,
    Serialize as RUMSerJson,
    Serializer as RUMJsonSerializer,
};

pub use serde_big_array;
pub use serde_big_array::BigArray as RUMSerDeBigArray;
pub use serde_json;


