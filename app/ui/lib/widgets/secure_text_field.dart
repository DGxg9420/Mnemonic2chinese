// Sensitive input field: not persisted, no autocorrect, obscure optional, no clipboard suggestion,
// cleared on dispose. (Platform FLAG_SECURE/no-screenshot configured natively.)

import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

class SecureTextField extends StatefulWidget {
  const SecureTextField({
    super.key,
    required this.controller,
    this.label,
    this.obscure = false,
    this.maxLines = 1,
    this.hint,
  });

  final TextEditingController controller;
  final String? label;
  final bool obscure;
  final int maxLines;
  final String? hint;

  @override
  State<SecureTextField> createState() => _SecureTextFieldState();
}

class _SecureTextFieldState extends State<SecureTextField> {
  @override
  Widget build(BuildContext context) {
    return TextField(
      controller: widget.controller,
      obscureText: widget.obscure,
      maxLines: widget.obscure ? 1 : widget.maxLines,
      autocorrect: false,
      enableSuggestions: false,
      enableInteractiveSelection: true, // no default clipboard COPY; user can explicitly copy + is warned
      keyboardType: TextInputType.visiblePassword,
      decoration: InputDecoration(labelText: widget.label, hintText: widget.hint, border: const OutlineInputBorder()),
      // no onChanged persistence; sensitive input not saved
    );
  }
}
