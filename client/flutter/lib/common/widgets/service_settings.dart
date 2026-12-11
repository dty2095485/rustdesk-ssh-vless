import 'package:flutter/material.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/consts.dart';
import 'package:flutter_hbb/models/platform_model.dart';

String _option(String key) => bind.mainGetOptionSync(key: key);

bool _validUrl(String value) {
  if (value.isEmpty) return false;
  final uri = Uri.tryParse(value);
  return uri != null &&
      uri.scheme == 'https' &&
      uri.host.isNotEmpty &&
      uri.userInfo.isEmpty &&
      !uri.hasQuery &&
      !uri.hasFragment;
}

bool _validRepoPart(String value) =>
    RegExp(r'^[A-Za-z0-9._-]+$').hasMatch(value);

Future<void> showUpdateSettings(BuildContext context) async {
  await showDialog<void>(
    context: context,
    builder: (_) => const _UpdateSettingsDialog(),
  );
}

class _UpdateSettingsDialog extends StatefulWidget {
  const _UpdateSettingsDialog();

  @override
  State<_UpdateSettingsDialog> createState() => _UpdateSettingsDialogState();
}

class _UpdateSettingsDialogState extends State<_UpdateSettingsDialog> {
  late final TextEditingController _checkUrl;
  late final TextEditingController _owner;
  late final TextEditingController _repo;
  late bool _enabled;
  String? _error;

  @override
  void initState() {
    super.initState();
    _checkUrl = TextEditingController(text: _option(kOptionUpdateCheckUrl));
    _owner =
        TextEditingController(text: _option(kOptionUpdateReleaseOwner));
    _repo = TextEditingController(text: _option(kOptionUpdateReleaseRepo));
    _enabled =
        _option(kOptionEnableCheckUpdate) == 'Y' && _checkUrl.text.isNotEmpty;
  }

  @override
  void dispose() {
    _checkUrl.dispose();
    _owner.dispose();
    _repo.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final checkUrl = _checkUrl.text.trim();
    final owner = _owner.text.trim();
    final repo = _repo.text.trim();
    if (_enabled &&
        (!_validUrl(checkUrl) ||
            !_validRepoPart(owner) ||
            !_validRepoPart(repo))) {
      setState(() => _error = translate('Invalid update service settings'));
      return;
    }
    await bind.mainSetOption(
        key: kOptionEnableCheckUpdate, value: _enabled ? 'Y' : 'N');
    await bind.mainSetOption(key: kOptionUpdateCheckUrl, value: checkUrl);
    await bind.mainSetOption(key: kOptionUpdateReleaseOwner, value: owner);
    await bind.mainSetOption(key: kOptionUpdateReleaseRepo, value: repo);
    if (mounted) Navigator.of(context).pop();
  }

  void _fillExample() {
    setState(() {
      _checkUrl.text = 'https://updates.example.com/version/latest';
      _owner.text = 'example-org';
      _repo.text = 'example-rustdesk';
    });
  }

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: Text(translate('Update settings')),
      content: SizedBox(
        width: 520,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(translate('Auto update')),
                value: _enabled,
                onChanged: (v) => setState(() => _enabled = v),
              ),
              TextField(
                controller: _checkUrl,
                decoration: InputDecoration(
                  labelText: translate('Update check URL'),
                  hintText: 'https://updates.example.com/version/latest',
                ),
              ),
              const SizedBox(height: 8),
              Row(
                children: [
                  Expanded(
                    child: TextField(
                      controller: _owner,
                      decoration: InputDecoration(
                        labelText: translate('Release owner'),
                        hintText: 'example-org',
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  Expanded(
                    child: TextField(
                      controller: _repo,
                      decoration: InputDecoration(
                        labelText: translate('Release repo'),
                        hintText: 'example-rustdesk',
                      ),
                    ),
                  ),
                ],
              ),
              if (_error != null) ...[
                const SizedBox(height: 8),
                Text(_error!, style: const TextStyle(color: Colors.red)),
              ],
              const SizedBox(height: 8),
              Align(
                alignment: Alignment.centerLeft,
                child: TextButton(
                  onPressed: _fillExample,
                  child: Text(translate('Fill example')),
                ),
              ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(translate('Cancel')),
        ),
        FilledButton(
          onPressed: _save,
          child: Text(translate('OK')),
        ),
      ],
    );
  }
}
