use crate::{bits::VALID_BITS, error::Result, lazy::LazyArray};
use byteorder::{LittleEndian, WriteBytesExt};
use std::{
    io::{Cursor, Read, Write},
    iter::FusedIterator,
};

/// An array that has fully been unpacked.
///
/// This array will always allocate 4096 shorts. For more efficient memory usage at the cost of performance,
/// consider using [`LazyArray`] which only unpacks on demand.
///
/// [`LazyArray`]: crate::lazy::LazyArray
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GreedyArray {
    array: Box<[u16; 4096]>,
}

impl GreedyArray {
    /// Takes the unpacked indices out of this array.
    #[inline]
    pub fn into_inner(self) -> Box<[u16; 4096]> {
        self.array
    }

    /// Returns the item at the given index.
    pub fn get(&self, index: usize) -> Option<u16> {
        self.array.get(index).copied()
    }

    /// Creates an iterator over the items of this array.
    pub fn iter(&self) -> GreedyArrayIter<'_> {
        self.into_iter()
    }

    /// Sets the item at the given index.
    pub fn set(&mut self, index: usize, value: u16) -> bool {
        if let Some(index) = self.array.get_mut(index) {
            *index = value;
            true
        } else {
            false
        }
    }

    /// Packs the array into a given array of words using the given amount of bits per block.
    pub(crate) fn pack_into(&self, words: &mut [u32], bits: u8) {
        match bits {
            1 => self.pack::<1>(words),
            2 => self.pack::<2>(words),
            3 => self.pack::<3>(words),
            4 => self.pack::<4>(words),
            5 => self.pack::<5>(words),
            6 => self.pack::<6>(words),
            8 => self.pack::<8>(words),
            16 => self.pack::<16>(words),
            _ => {
                // Amount of indices that fit in a single 32-bit integer.
                let per_word = (u32::BITS / u32::from(bits)) as usize;
                for (out, indices) in words.iter_mut().zip(self.array.chunks(per_word)) {
                    *out = Self::pack_word(indices, u32::from(bits));
                }
            }
        }
    }

    /// [`pack_into`](Self::pack_into) for a bit size known at compile time, which lets the
    /// compiler unroll each word.
    fn pack<const BITS: u32>(&self, words: &mut [u32]) {
        let per_word = (u32::BITS / BITS) as usize;
        let mask = !(!0u32 << BITS);
        let mut chunks = self.array.chunks_exact(per_word);
        let mut out = words.iter_mut();
        for (indices, word) in chunks.by_ref().zip(out.by_ref()) {
            let mut packed = 0;
            for (slot, &index) in (0..).zip(indices) {
                packed |= (u32::from(index) & mask) << (slot * BITS);
            }
            *word = packed;
        }
        // 3, 5 and 6 bits leave a last, partly filled word.
        if let (Some(word), rest) = (out.next(), chunks.remainder())
            && !rest.is_empty()
        {
            *word = Self::pack_word(rest, BITS);
        }
    }

    /// Serializes the array to disk using the given amount of bits per block.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `writer` fails.
    pub fn to_disk<W>(&self, writer: &mut Cursor<W>, bits: u32) -> Result<()>
    where
        Cursor<W>: Write,
    {
        let per_word = (u32::BITS / bits) as usize;
        if let Ok(small) = u8::try_from(bits)
            && VALID_BITS.contains(&small)
        {
            // Packed whole and written at once: at most 2048 words, for 16 bits.
            let mut words = [0u32; 4096 / 2];
            let words = &mut words[..4096usize.div_ceil(per_word)];
            self.pack_into(words, small);
            for word in words.iter_mut() {
                *word = word.to_le();
            }
            writer.write_all(bytemuck::cast_slice::<u32, u8>(words))?;
            return Ok(());
        }
        for indices in self.array.chunks(per_word) {
            writer.write_u32::<LittleEndian>(Self::pack_word(indices, bits))?;
        }

        Ok(())
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "slot is below 32, the most indices that fit in one word"
    )]
    fn pack_word(indices: &[u16], bits: u32) -> u32 {
        let mask = !(!0u32 << bits);
        indices.iter().enumerate().fold(0, |word, (slot, &index)| {
            word | ((u32::from(index) & mask) << (slot as u32 * bits))
        })
    }

    /// Deserializers the packed array from disk.
    ///
    /// # Errors
    ///
    /// Returns an error if the reader runs out of data or fails to read.
    pub fn from_disk<R>(reader: &mut Cursor<R>, bits: u8) -> Result<Self>
    where
        Cursor<R>: Read,
    {
        let per_word = u32::BITS / u32::from(bits);
        let word_count = 4096u32.div_ceil(per_word);

        let mut words = vec![0; word_count as usize];
        reader.read_exact(bytemuck::cast_slice_mut::<u32, u8>(&mut words))?;

        Ok(Self::unpack(&words, bits))
    }

    #[inline]
    pub(crate) fn unpack(words: &[u32], bits: u8) -> Self {
        let mut array = Box::new([0u16; 4096]);

        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            // Safety: The condition above ensures that the host supports AVX-2. Therefore this function is safe to call.
            unsafe { Self::unpack_avx(bits, words, &mut array) };
            return Self { array };
        }

        // Fall back to regular implementation if AVX-2 is not supported.
        Self::unpack_nonsimd(bits, words, array.as_mut());

        Self { array }
    }

    /// # Safety
    ///
    ///
    /// This function must only be called if the host CPU supports the `avx2` feature. Calling this function
    /// otherwise will result in an abort due to illegal instructions.
    ///
    /// # Panics
    ///
    /// This function panics if `words` is too small for `bits`. In other words, `words.len() >= 4096 / (32 / bits)`.
    /// Furthermore, `BITS` must be valid, i.e. it is either 1, 2, 3, 4, 5, 6, 8 or 16.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    pub fn unpack_avx(bits: u8, words: &[u32], indices: &mut [u16; 4096]) {
        // Bits are compile-time constants using generics to enable more bitsize-specific optimisations.
        match bits {
            1 => Self::unpack_oct::<1>(words, indices),
            2 => Self::unpack_oct::<2>(words, indices),
            4 => Self::unpack_oct::<4>(words, indices),
            // TODO: Maybe accelerate with SIMD?
            3 => Self::unpack_scalar::<3>(words, indices),
            5 => Self::unpack_scalar::<5>(words, indices),
            6 => Self::unpack_scalar::<6>(words, indices),
            8 => Self::unpack_oct::<8>(words, indices),
            16 => Self::unpack_oct::<16>(words, indices),
            _ => unimplemented!(),
        }
    }

    // TODO: This function is even faster but the output format makes it difficult to use.
    // #[inline]
    // #[target_feature(enable = "avx2")]
    // pub unsafe fn unpack_oct_interleaved<const BITS: i32>(mut words: &[u32], indices: &mut [u16; 4096]) {
    //     use std::arch::x86_64::{
    //         __m256i, _mm256_loadu_si256, _mm256_set1_epi32, _mm256_srlv_epi32,
    //         _mm256_and_si256, _mm256_packus_epi32, _mm256_permutex_epi64,
    //         _mm256_castsi256_si128, _mm256_srli_epi32
    //     };
    //
    //     const SIMD_LANES: u32 = 8;
    //
    //     let blocks_per_word = u32::BITS / BITS as u32;
    //     let word_count = 4096 / blocks_per_word;
    //     words = &words[..word_count as usize];
    //
    //     let vmask = _mm256_set1_epi32(!(!0u32 << BITS as u32) as i32);
    //     let vshift = _mm256_set1_epi32(BITS as i32);
    //
    //     let mut offset = 0;
    //     let (chunks, rem) = words.as_chunks::<8>();
    //     for chunk in chunks {
    //         let mut vwords = unsafe {
    //             _mm256_loadu_si256(chunk.as_ptr().cast::<__m256i>())
    //         };
    //
    //         for _ in 0..blocks_per_word {
    //             let vmasked = _mm256_and_si256(vwords, vmask);
    //             let vpacked = _mm256_packus_epi32(vmasked, vmasked);
    //             let vperm = unsafe { _mm256_permutex_epi64::<0b11011000>(vpacked) };
    //
    //             let vtrunc = _mm256_castsi256_si128(vperm);
    //             debug_assert!(offset <= 4088);
    //             unsafe {
    //                 std::ptr::copy_nonoverlapping(
    //                     (&raw const vtrunc).cast::<u16>(),
    //                     indices.as_mut_ptr().add(offset),
    //                     8
    //                 );
    //             }
    //
    //             offset += 8;
    //
    //             vwords = _mm256_srli_epi32::<BITS>(vwords);
    //         }
    //     }
    // }

    /// Unpacks the array using AVX-2 instructions. This function uses SIMD to unpack 8 words per iteration instead of unpacking
    /// them one by one. It only supports bit sizes that are a power of 2. Other bit sizes must still be unpacked normally.
    ///
    /// # Safety
    ///
    /// This function must only be called if the host CPU supports the `avx2` feature. Calling this function
    /// otherwise will result in an abort due to illegal instructions.
    ///
    /// # Panics
    ///
    /// This function panics if `words` is too small for `BITS`. In other words, `words.len() >= 4096 / (32 / BITS)`.
    /// Furthermore, `BITS` must be valid, i.e. it is either 1, 2, 4, 8 or 16.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    #[expect(
        clippy::too_many_lines,
        reason = "one straight-line SIMD kernel per bit size in a single match, with no seam to split at"
    )]
    pub fn unpack_oct<const BITS: u8>(mut words: &[u32], indices: &mut [u16; 4096]) {
        use std::arch::x86_64::{
            __m128i, _mm_cvtsi32_si128, _mm_loadu_si128, _mm_set_epi32, _mm_set1_epi32,
            _mm_storeu_si128, _mm256_and_si256, _mm256_packus_epi32, _mm256_permute4x64_epi64,
            _mm256_set_epi32, _mm256_set_m128i, _mm256_set1_epi32, _mm256_srl_epi32,
            _mm256_srlv_epi32,
        };

        const SIMD_LANES: u32 = 8;

        let blocks_per_word = u32::BITS / u32::from(BITS);
        let sets_per_word = blocks_per_word / SIMD_LANES;

        // Limit words to max size for these bits
        let max_len = 4096 / blocks_per_word;

        assert!(words.len() >= max_len as usize);
        words = &words[..max_len as usize];

        match BITS {
            // These all just process at most one word at a time.
            1 | 2 | 4 => {
                let bits = i32::from(BITS);

                let vmask = _mm256_set1_epi32((!(!0u32 << bits)).cast_signed());

                // Shifts each of the 8 lanes to their respective location in the word
                // This is in reverse because the first argument is for the last line, etc.
                let vshift = _mm256_set_epi32(
                    7 * bits,
                    6 * bits,
                    5 * bits,
                    4 * bits,
                    3 * bits,
                    2 * bits,
                    bits,
                    0,
                );

                // Shifts all lanes to their next location in the word.
                let vshiftall = _mm_cvtsi32_si128(8 * bits);

                let mut w = 0;
                let mut offset = 0;

                // Decode 32 blocks per word.
                // We do this in 4 sets of 8 for BITS = 1
                // or 2 sets of 8 for BITS = 2
                // or 1 set of 8 for BITS = 4
                while w < words.len() {
                    let mut vword = _mm256_set1_epi32(words[w].cast_signed());

                    // Use variable shifts since each lane needs to be shifted by a different amount.
                    vword = _mm256_srlv_epi32(vword, vshift);

                    let mut s = 0;
                    while s < sets_per_word - 1 {
                        // Applies the mask to extract the bits
                        let vmasked = _mm256_and_si256(vword, vmask);
                        let vpack = _mm256_packus_epi32(vmasked, vmasked);
                        // Fix the ordering of the lanes.
                        let vshorts = _mm256_permute4x64_epi64::<0b1101_1000>(vpack);

                        debug_assert!(offset <= 4080);
                        unsafe {
                            std::ptr::copy_nonoverlapping(
                                (&raw const vshorts).cast::<u16>(),
                                indices.as_mut_ptr().add(offset),
                                8,
                            );
                        }

                        // This uses an `srl` intrinsics instead of an `srlv` one because
                        // `vshiftall` is the same for all lanes. This gives a 24% performance
                        // boost for BITS = 1 and 15% for BITS = 2.
                        vword = _mm256_srl_epi32(vword, vshiftall);

                        offset += 8;
                        s += 1;
                    }

                    // Last set does not need a shift all at the end
                    let vmasked = _mm256_and_si256(vword, vmask);
                    let vpack = _mm256_packus_epi32(vmasked, vmasked);
                    let vshorts = _mm256_permute4x64_epi64::<0b1101_1000>(vpack);

                    debug_assert!(offset <= 4088);
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            (&raw const vshorts).cast::<u16>(),
                            indices.as_mut_ptr().add(offset),
                            8,
                        );
                    }

                    offset += 8;
                    w += 1;
                }
            }
            8 => {
                // When BITS = 8 we instead load two words per iteration. Since each word has 4 blocks,
                // we put the first word in the lower 4 lanes and the second word in the upper 4 lanes.
                // Then we perform the regular unpack algorithm on both words at the same time, unpacking
                // 8 blocks from 64 bits in a single operation.

                let vmask = _mm256_set1_epi32((!(!0u32 << u32::from(BITS))).cast_signed());

                let bits = i32::from(BITS);
                // Create a 128-bit vector with the correct shifts...
                let vshift_half = _mm_set_epi32(3 * bits, 2 * bits, bits, 0);
                // ... and then duplicate it.
                let vshift = _mm256_set_m128i(vshift_half, vshift_half);

                let mut offset = 0;

                // 4 blocks per word so we load two words at once
                // Safety: This is safe because 4096 / (32 / 8) = 128 is divisible by 2
                // so we have no remainder.
                let chunks = unsafe { words.as_chunks_unchecked::<2>() };
                for chunk in chunks {
                    let [a, b] = chunk;

                    // Broadcast the first word into 4 lanes
                    let vlo = _mm_set1_epi32(a.cast_signed());
                    // Broadcast the second word into 4 lanes
                    let vhi = _mm_set1_epi32(b.cast_signed());

                    // Then combine these two into one larger vector
                    let vwords = _mm256_set_m128i(vhi, vlo);

                    let vshifted = _mm256_srlv_epi32(vwords, vshift);
                    let vmasked = _mm256_and_si256(vshifted, vmask);

                    let vpack = _mm256_packus_epi32(vmasked, vmasked);
                    let vperm = _mm256_permute4x64_epi64::<0b1101_1000>(vpack);

                    debug_assert!(
                        indices.len() - offset >= 8,
                        "unpack_oct<8> buffer overflow, this is a bug"
                    );

                    // Safety: `vperm` and `indices` do not overlap. `vperm` has enough memory to copy
                    // 16 shorts (16x16 = 256) but we only use the first half of this. There are also still 8 indices
                    // left to write to.
                    unsafe {
                        std::ptr::copy_nonoverlapping(
                            (&raw const vperm).cast::<u16>(),
                            indices.as_mut_ptr().add(offset),
                            8,
                        );
                    }

                    offset += 8;
                }
            }
            16 => {
                // When `BITS = 16` we load 4 words and them immediately store them into the indices array.
                // This is done using SIMD because it can load and store multiple words at the same time.

                // Safety: The length of `words` is explicitly set to 4096 / (32 / 16) = 2048 above,
                // which is divisible by 4.
                let chunks = unsafe { words.as_chunks_unchecked::<4>() };

                let mut offset = 0;
                for chunk in chunks {
                    // Safety: This is safe because `chunk` is valid and always has 4 words of data.
                    // This is an unaligned load so we do not care about alignment.
                    #[expect(
                        clippy::cast_ptr_alignment,
                        reason = "`_mm_loadu_si128` is an unaligned load"
                    )]
                    let vwords = unsafe { _mm_loadu_si128(chunk.as_ptr().cast::<__m128i>()) };

                    // Then immediately write to the output array because the data is already in the correct other.

                    // Safety: This is safe because `chunks` contains the exact amount of chunks to reach 4096 shorts
                    // and does not leave the allocation.
                    #[expect(
                        clippy::cast_ptr_alignment,
                        reason = "`_mm_storeu_si128` is an unaligned store"
                    )]
                    let arr_ptr = unsafe { indices.as_mut_ptr().add(offset).cast::<__m128i>() };

                    // Safety: By the evaluation above we know that `arr_ptr` points to a valid array with enough
                    // range lef to write into. This is an unaligned store so we do not core about alignment.
                    unsafe { _mm_storeu_si128(arr_ptr, vwords) };

                    offset += 8;
                }
            }
            _ => unimplemented!("invalid BITS generic for `unpack_oct`"),
        }
    }

    /// [`unpack_nonsimd`](Self::unpack_nonsimd) for a bit size known at compile time, which lets
    /// the compiler unroll each word.
    ///
    /// # Panics
    ///
    /// Panics if `words` is shorter than `4096 / (32 / BITS)`, rounded up.
    #[cfg(target_arch = "x86_64")]
    fn unpack_scalar<const BITS: u32>(words: &[u32], indices: &mut [u16; 4096]) {
        let per_word = (u32::BITS / BITS) as usize;
        let mask = !(!0u32 << BITS);
        let words = &words[..4096usize.div_ceil(per_word)];
        let mut chunks = indices.chunks_exact_mut(per_word);
        let mut words = words.iter();
        for (out, &word) in chunks.by_ref().zip(words.by_ref()) {
            for (slot, index) in (0..).zip(out) {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "the mask keeps at most 16 bits, the largest valid bit size"
                )]
                let value = ((word >> (slot * BITS)) & mask) as u16;
                *index = value;
            }
        }
        if let Some(&word) = words.next() {
            for (slot, index) in (0..).zip(chunks.into_remainder()) {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "the mask keeps at most 16 bits, the largest valid bit size"
                )]
                let value = ((word >> (slot * BITS)) & mask) as u16;
                *index = value;
            }
        }
    }

    #[inline]
    pub fn unpack_nonsimd(bits: u8, mut words: &[u32], indices: &mut [u16]) {
        let per_word = u32::BITS / u32::from(bits);
        let max_len = 4096u32.div_ceil(per_word);
        words = &words[..max_len as usize];

        let mask = !(!0u32 << bits);

        let mut offset = 0;
        for mut word in words.iter().copied() {
            for _ in 0..per_word {
                if offset == 4096 {
                    break;
                }

                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "the mask keeps at most 16 bits, the largest valid bit size"
                )]
                let value = (word & mask) as u16;
                indices[offset] = value;
                word >>= bits;
                offset += 1;
            }
        }
    }
}

pub struct GreedyArrayIter<'a> {
    // Right now this is just a newtype around the standard library slice iterators,
    // but making this a newtype allows us to change it in the future without breaking anything.
    iter: std::iter::Copied<std::slice::Iter<'a, u16>>,
}

impl Iterator for GreedyArrayIter<'_> {
    type Item = u16;

    #[inline]
    fn next(&mut self) -> Option<u16> {
        self.iter.next()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl ExactSizeIterator for GreedyArrayIter<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.iter.len()
    }
}

impl FusedIterator for GreedyArrayIter<'_> {}

impl<'a> IntoIterator for &'a GreedyArray {
    type Item = u16;
    type IntoIter = GreedyArrayIter<'a>;

    #[inline]
    fn into_iter(self) -> GreedyArrayIter<'a> {
        GreedyArrayIter {
            iter: self.array.iter().copied(),
        }
    }
}

impl From<Box<[u16; 4096]>> for GreedyArray {
    #[inline]
    fn from(array: Box<[u16; 4096]>) -> GreedyArray {
        Self { array }
    }
}

impl From<&LazyArray> for GreedyArray {
    fn from(array: &LazyArray) -> GreedyArray {
        let words = array.words();
        GreedyArray::unpack(words, array.bits())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bits::{VALID_BITS, expected_word_count};

    fn deterministic_array(bits: u8) -> GreedyArray {
        let max = if bits == 16 {
            u16::MAX
        } else {
            (1u16 << bits) - 1
        };
        let mut array = Box::new([0u16; 4096]);
        // `max + 1` is a power of two, so masking with `max` is `% (max + 1)`.
        for (i, slot) in (0u16..).zip(array.iter_mut()) {
            *slot = i & max;
        }
        GreedyArray::from(array)
    }

    #[test]
    fn word_count_matches_expected_for_every_valid_width() {
        for bits in VALID_BITS {
            let expected_words = expected_word_count(bits);
            let array = deterministic_array(bits);

            let mut buf = Cursor::new(Vec::new());
            array.to_disk(&mut buf, u32::from(bits)).unwrap();
            let bytes = buf.into_inner();

            assert_eq!(
                bytes.len(),
                expected_words * 4,
                "bits={bits}: encoded byte length"
            );

            let decoded = GreedyArray::from_disk(&mut Cursor::new(bytes.as_slice()), bits).unwrap();
            assert_eq!(decoded, array, "bits={bits}: round trip through from_disk");
        }
    }

    #[test]
    fn decode_encode_byte_identity_for_every_valid_width() {
        for bits in VALID_BITS {
            let array = deterministic_array(bits);

            let mut first = Cursor::new(Vec::new());
            array.to_disk(&mut first, u32::from(bits)).unwrap();
            let first_bytes = first.into_inner();

            let decoded =
                GreedyArray::from_disk(&mut Cursor::new(first_bytes.as_slice()), bits).unwrap();

            let mut second = Cursor::new(Vec::new());
            decoded.to_disk(&mut second, u32::from(bits)).unwrap();
            let second_bytes = second.into_inner();

            assert_eq!(
                first_bytes, second_bytes,
                "bits={bits}: decode -> encode is not byte-identical"
            );
        }
    }

    /// For bit sizes that do not divide 32 evenly (3, 5, 6), the final word's slots past
    /// the 4096th index are padding. Garbage left in them by whatever wrote the record must
    /// not leak into the decoded indices.
    #[test]
    fn trailing_slot_garbage_is_ignored_on_decode() {
        for bits in [3u8, 5, 6] {
            let per_word = u32::BITS / u32::from(bits);
            let word_count = expected_word_count(bits);
            let used_in_last_word = 4096 - (word_count - 1) * per_word as usize;

            let mut words = vec![0u32; word_count];
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a word holds at most 32 indices"
            )]
            let tail_values: Vec<u16> = (0..used_in_last_word as u16)
                .map(|i| i % (1 << bits))
                .collect();

            let mut last_word = 0u32;
            for (i, &v) in (0u32..).zip(&tail_values) {
                last_word |= u32::from(v) << (i * u32::from(bits));
            }
            // Poison every bit past the slots actually used in the last word.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a word holds at most 32 indices"
            )]
            let used_bits = used_in_last_word as u32 * u32::from(bits);
            last_word |= u32::MAX << used_bits;
            words[word_count - 1] = last_word;

            let array = GreedyArray::unpack(&words, bits);
            let base = 4096 - used_in_last_word;
            for (i, &expected) in tail_values.iter().enumerate() {
                assert_eq!(
                    array.get(base + i),
                    Some(expected),
                    "bits={bits}: trailing slot {i} corrupted by padding garbage"
                );
            }
        }
    }

    /// The reverse direction: encoding must zero-fill the unused high bits of a padded
    /// final word rather than leaving whatever was in the output buffer.
    #[test]
    fn encode_zero_fills_the_padded_final_word() {
        for bits in [3u8, 5, 6] {
            let per_word = u32::BITS / u32::from(bits);
            let word_count = expected_word_count(bits);
            let used_in_last_word = 4096 - (word_count - 1) * per_word as usize;

            let mut array = Box::new([0u16; 4096]);
            // Max value that fits, so any bit that should be zero but isn't would show up.
            for slot in &mut array[4096 - used_in_last_word..] {
                *slot = (1u16 << bits) - 1;
            }
            let array = GreedyArray::from(array);

            let mut buf = Cursor::new(Vec::new());
            array.to_disk(&mut buf, u32::from(bits)).unwrap();
            let bytes = buf.into_inner();

            let last_word_bytes = &bytes[(word_count - 1) * 4..word_count * 4];
            let last_word = u32::from_le_bytes(last_word_bytes.try_into().unwrap());

            #[expect(
                clippy::cast_possible_truncation,
                reason = "a word holds at most 32 indices"
            )]
            let used_bits = used_in_last_word as u32 * u32::from(bits);
            assert_eq!(
                last_word & (u32::MAX << used_bits),
                0,
                "bits={bits}: padded high bits of the final word were not zero-filled"
            );
        }
    }

    /// The words the plain per-word packer writes.
    fn packed_per_word(array: &GreedyArray, bits: u8) -> Vec<u8> {
        let per_word = (u32::BITS / u32::from(bits)) as usize;
        array
            .array
            .chunks(per_word)
            .flat_map(|indices| GreedyArray::pack_word(indices, u32::from(bits)).to_le_bytes())
            .collect()
    }

    /// The unrolled packers and unpackers agree with the plain per-word packer.
    #[test]
    fn packing_matches_the_per_word_packer_at_every_bit_size() {
        for bits in VALID_BITS {
            let array = deterministic_array(bits);
            let mut out = Cursor::new(Vec::new());
            array.to_disk(&mut out, u32::from(bits)).unwrap();
            let out = out.into_inner();
            assert_eq!(out, packed_per_word(&array, bits), "{bits} bits");

            let words: Vec<u32> = out
                .as_chunks::<4>()
                .0
                .iter()
                .map(|w| u32::from_le_bytes(*w))
                .collect();
            assert_eq!(GreedyArray::unpack(&words, bits), array, "{bits} bits");
        }
    }
}
