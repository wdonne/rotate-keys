mod resource;

use kube::CustomResourceExt;
use crate::resource::RotateKeys;

fn main() {
    print!(
        "{}",
        yaml_serde::to_string(&RotateKeys::crd()).unwrap()
    )
}
