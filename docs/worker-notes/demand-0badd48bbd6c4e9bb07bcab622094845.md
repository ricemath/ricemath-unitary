# demand-0badd48bbd6c4e9bb07bcab622094845 (post-check round)
- Removed committed python/pyrmunitary.egg-info (4 files): file budget 10 -> 6.
- setup.py: egg_info egg_base under target/python-build so pip wheel stops writing egg-info into python/.
- Vulture items are ctypes argtypes/restype, function metadata and setuptools has_ext_modules hooks (renamed unchanged code / task-required); left as false positives.
