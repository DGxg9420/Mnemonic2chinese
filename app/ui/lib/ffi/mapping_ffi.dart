// Dart FFI binding to Rust `mapping-ffi` -> `mapping-core`. Security logic ONLY in Rust.
// No per-platform reimplementation; no custom crypto; no UI-layer BIP39; no network.
// NOTE: requires native mapping_ffi library built per platform; not built/verified on this host.

import 'dart:ffi';
import 'dart:io';
import 'package:ffi/ffi.dart';

// ---- native signatures ----
typedef _GenTableNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _GenTableDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _VerifyNative = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _VerifyDart = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _EncodeNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, IntPtr);
typedef _EncodeDart = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, int);
typedef _RoundtripNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, IntPtr);
typedef _CustomOutputNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>, Pointer<Utf8>);
typedef _SignNative = Pointer<Utf8> Function(Pointer<Utf8>, Pointer<Utf8>);
typedef _FreeNative = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);

/// Thin safe wrapper. Strings are UTF-8. Returned native strings are freed.
/// Secrets passed in memory only; never persisted; never logged.
class MappingFfi {
  MappingFfi._(this._lib);

  final DynamicLibrary _lib;
  late final _GenTableDart _genTable =
      _lib.lookupFunction<_GenTableNative, _GenTableDart>('mapping_ffi_generate_table');
  late final _VerifyDart _verify =
      _lib.lookupFunction<_VerifyNative, _VerifyDart>('mapping_ffi_verify_table');
  late final _EncodeDart _encode =
      _lib.lookupFunction<_EncodeNative, _EncodeDart>('mapping_ffi_encode');
  late final _EncodeDart _decode =
      _lib.lookupFunction<_EncodeNative, _EncodeDart>('mapping_ffi_decode');
  late final _EncodeDart _roundtrip =
      _lib.lookupFunction<_RoundtripNative, _EncodeDart>('mapping_ffi_roundtrip');
  late final _CustomOutputNative _customOutput =
      _lib.lookupFunction<_CustomOutputNative, _CustomOutputNative>('mapping_ffi_custom_output');
  late final _SignNative _signTable =
      _lib.lookupFunction<_SignNative, _SignNative>('mapping_ffi_sign_table');
  late final _FreeDart _free =
      _lib.lookupFunction<_FreeNative, _FreeDart>('mapping_ffi_free_string');

  static MappingFfi open() {
    final lib = _openNative();
    return MappingFfi._(lib);
  }

  static DynamicLibrary _openNative() {
    if (Platform.isAndroid) return DynamicLibrary.open('libmapping_ffi.so');
    if (Platform.isIOS) return DynamicLibrary.process();
    if (Platform.isMacOS) return DynamicLibrary.open('libmapping_ffi.dylib');
    if (Platform.isWindows) return DynamicLibrary.open('mapping_ffi.dll');
    if (Platform.isLinux) return DynamicLibrary.open('libmapping_ffi.so');
    throw UnsupportedError('unsupported platform');
  }

  String _take(Pointer<Utf8> p) {
    try {
      return p.toDartString();
    } finally {
      _free(p);
    }
  }

  String generateTable(String tableVersion, String tableId) {
    final a = tableVersion.toNativeUtf8();
    final b = tableId.toNativeUtf8();
    try {
      return _take(_genTable(a, b));
    } finally {
      calloc.free(a);
      calloc.free(b);
    }
  }

  String verifyTable(String tableJson) {
    final a = tableJson.toNativeUtf8();
    try {
      return _take(_verify(a));
    } finally {
      calloc.free(a);
    }
  }

  /// `mnemonic` is secret; not persisted/logged; output is sensitive (not saved by this layer).
  String encode(String tableJson, String mnemonic, int length) {
    final a = tableJson.toNativeUtf8();
    final b = mnemonic.toNativeUtf8();
    try {
      return _take(_encode(a, b, length));
    } finally {
      calloc.free(a);
      calloc.free(b);
    }
  }

  /// `outputChars` (N-char secret output) is secret; not persisted/logged; result sensitive.
  String decode(String tableJson, String outputChars, int length) {
    final a = tableJson.toNativeUtf8();
    final b = outputChars.toNativeUtf8();
    try {
      return _take(_decode(a, b, length));
    } finally {
      calloc.free(a);
      calloc.free(b);
    }
  }

  String roundtrip(String tableJson, String mnemonic, int length) {
    final a = tableJson.toNativeUtf8();
    final b = mnemonic.toNativeUtf8();
    try {
      return _take(_roundtrip(a, b, length));
    } finally {
      calloc.free(a);
      calloc.free(b);
    }
  }

  /// `mnemonic` + `outputChars` are secret; not persisted/logged. Returns no-secret table json.
  String customOutput(String tableVersion, String tableId, String sourceWordsSpaceJoined, String outputCharsConcat) {
    final a = tableVersion.toNativeUtf8();
    final b = tableId.toNativeUtf8();
    final c = sourceWordsSpaceJoined.toNativeUtf8();
    final d = outputCharsConcat.toNativeUtf8();
    try {
      return _take(_customOutput(a, b, c, d));
    } finally {
      calloc.free(a);
      calloc.free(b);
      calloc.free(c);
      calloc.free(d);
    }
  }

  /// `secretKeyHex` is secret; not persisted/logged. Returns signed no-secret table json.
  String signTable(String tableJson, String secretKeyHex) {
    final a = tableJson.toNativeUtf8();
    final b = secretKeyHex.toNativeUtf8();
    try {
      return _take(_signTable(a, b));
    } finally {
      calloc.free(a);
      calloc.free(b);
    }
  }
}
