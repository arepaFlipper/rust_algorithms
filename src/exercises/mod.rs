pub mod arguments_optional;
pub mod binary_agents;
pub mod convert_html_entities;
pub mod diff_two_arrays;
pub mod dna_pairing;
pub mod drop_it;
pub mod everything_be_true;
pub mod make_a_person;
pub mod map_the_debris;
pub mod missing_letters;
pub mod pig_latin;
pub mod search_and_replace;
pub mod seek_and_destroy;
pub mod smallest_common_multiple;
pub mod sorted_union;
pub mod spinal_tab_case;
pub mod steamroller;
pub mod sum_all_numbers_in_range;
pub mod sum_all_primes;
pub mod sum_odd_fibonacci_numbers;
pub mod wherefore_art_thou;

/// Runs the same tests against several solutions of an exercise.
///
/// Inside the tests, call the solution being tested as `solution(...)`.
/// Each solution gets its own test module, so the results show which
/// solution passed or failed (e.g. `tests::solution1::test1`).
///
/// ```ignore
/// #[cfg(test)]
/// mod tests {
///     use super::*;
///
///     crate::test_solutions!([sum_all, solution1], {
///         #[test]
///         fn test1() {
///             assert_eq!(solution(&mut [1, 4]), 10);
///         }
///     });
/// }
/// ```
#[macro_export]
macro_rules! test_solutions {
    // Takes the test block as one token tree so it can be repeated
    // once per solution.
    ([$($solution:ident),+ $(,)?], $tests:tt) => {
        $( $crate::test_solutions!(@one $solution, $tests); )+
    };
    (@one $solution:ident, { $($tests:tt)* }) => {
        mod $solution {
            #[allow(unused_imports)]
            use super::*;
            #[allow(unused_imports)]
            use super::$solution as solution;

            $($tests)*
        }
    };
}
