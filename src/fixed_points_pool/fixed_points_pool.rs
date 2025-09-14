// use scrypto::prelude::*;
// #[blueprint]
// mod planetswap_module {
//     struct FixedPointsPool {
//         pub name: String,
//     }
//     impl FixedPointsPool {
//         pub fn new() -> Global<FixedPointsPool> {
//             let component = FixedPointsPool {
//                     name : "abc".to_string()
//                 }
//                 .instantiate()
//                 .prepare_to_globalize(OwnerRole::None)
//                 .globalize();
//             component
//         }
//     }
// }