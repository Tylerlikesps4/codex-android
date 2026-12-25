//! Android JNI bindings for `com.codex.app.data.CodexNativeBridge`.
//! Enabled via `--features android-jni` when compiling `libcodex_core.so` for Android ABIs.

#![cfg(feature = "android-jni")]

use crate::api;
use jni::objects::{JClass, JString};
use jni::sys::{jboolean, jint, jstring};
use jni::JNIEnv;

fn read_str(env: &mut JNIEnv, s: &JString) -> String {
    if s.is_null() {
        return String::new();
    }
    env.get_string(s).map(Into::into).unwrap_or_default()
}

fn to_jstring(env: &mut JNIEnv, text: &str) -> jstring {
    env.new_string(text)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeRebuildAndStats(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::rebuild_and_stats_json(&vp))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeLoadAllDocuments(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::load_all_documents_json(&vp))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeSaveDocument(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    rel_path: JString,
    content: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let rp = read_str(&mut env, &rel_path);
    let body = read_str(&mut env, &content);
    to_jstring(&mut env, &api::save_document_json(&vp, &rp, &body))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativePatchProperty(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    rel_path: JString,
    key: JString,
    value_json: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let rp = read_str(&mut env, &rel_path);
    let k = read_str(&mut env, &key);
    let vj = read_str(&mut env, &value_json);
    to_jstring(&mut env, &api::patch_property_json(&vp, &rp, &k, &vj))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeSearch(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    query: JString,
    limit: jint,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let q = read_str(&mut env, &query);
    to_jstring(&mut env, &api::search_json(&vp, &q, limit.max(1) as usize))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeBacklinksAndUnlinked(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    entity_id: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let eid = read_str(&mut env, &entity_id);
    to_jstring(&mut env, &api::backlinks_and_unlinked_json(&vp, &eid))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeListTasks(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    include_done: jboolean,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::list_tasks_json(&vp, include_done != 0))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeLoadSchemas(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::load_schemas_json(&vp))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeSaveSchema(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    schema_json: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let sj = read_str(&mut env, &schema_json);
    to_jstring(&mut env, &api::save_schema_json(&vp, &sj))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeLintAndTimeline(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::lint_and_timeline_json(&vp))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeBuildGraph(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    at_date: JString,
    typed_only: jboolean,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let ad = read_str(&mut env, &at_date);
    let at_opt = if ad.trim().is_empty() { None } else { Some(ad.as_str()) };
    to_jstring(&mut env, &api::build_graph_json(&vp, at_opt, typed_only != 0))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeCompileManuscript(
    mut env: JNIEnv,
    _class: JClass,
    vault_path: JString,
    outline_rel_path: JString,
    format: JString,
    output_path: JString,
) -> jstring {
    let vp = read_str(&mut env, &vault_path);
    let orp = read_str(&mut env, &outline_rel_path);
    let fmt = read_str(&mut env, &format);
    let out = read_str(&mut env, &output_path);
    to_jstring(&mut env, &api::compile_manuscript_json(&vp, &orp, &fmt, &out))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeSemanticMerge(
    mut env: JNIEnv,
    _class: JClass,
    base: JString,
    ours: JString,
    theirs: JString,
) -> jstring {
    let b = read_str(&mut env, &base);
    let o = read_str(&mut env, &ours);
    let t = read_str(&mut env, &theirs);
    to_jstring(&mut env, &api::semantic_merge_json(&b, &o, &t))
}

#[no_mangle]
pub extern "system" fn Java_com_codex_app_data_CodexNativeBridge_nativeImportCsp2Json(
    mut env: JNIEnv,
    _class: JClass,
    raw_json: JString,
    vault_path: JString,
) -> jstring {
    let raw = read_str(&mut env, &raw_json);
    let vp = read_str(&mut env, &vault_path);
    to_jstring(&mut env, &api::import_csp2_json_str(&raw, &vp))
}
