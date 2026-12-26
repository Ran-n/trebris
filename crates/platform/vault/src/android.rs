/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:27:35.612260
+ Revised: 	2026/12/26 19:27:35.612260
*/

//! The Android Keystore, through the activity (packaging/android/MainActivity.kt).

use crate::KeeperError;
use jni::objects::{JByteArray, JValue};
use trebris_android::with_activity;

pub(crate) async fn read(name: &str) -> Result<Option<Vec<u8>>, KeeperError> {
    let read = with_activity(|env, activity| {
        let name = env.new_string(name)?;
        let secret = env
            .call_method(
                activity,
                "readSecret",
                "(Ljava/lang/String;)[B",
                &[JValue::Object(&name)],
            )?
            .l()?;
        if secret.is_null() {
            return Ok(None);
        }
        Ok(Some(env.convert_byte_array(JByteArray::from(secret))?))
    });
    read.map_err(|err| KeeperError(err.to_string()))
}

pub(crate) async fn write(name: &str, bytes: &[u8]) -> Result<(), KeeperError> {
    let written = with_activity(|env, activity| {
        let name = env.new_string(name)?;
        let bytes = env.byte_array_from_slice(bytes)?;
        let given = [JValue::Object(&name), JValue::Object(&bytes)];
        env.call_method(activity, "writeSecret", "(Ljava/lang/String;[B)V", &given)?;
        Ok(())
    });
    written.map_err(|err| KeeperError(err.to_string()))
}
