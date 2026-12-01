import ctypes, re, sys
hdr = open('/opt/cuda/include/cuda.h').read()
m = re.search(r'typedef enum CUdevice_attribute_enum \{(.*?)\} CUdevice_attribute;', hdr, re.S)
attrs = re.findall(r'(CU_DEVICE_ATTRIBUTE_\w+)\s*=\s*(\d+),?\s*(?:/\*\*<\s*(.*?)\s*\*/)?', m.group(1), re.S)
cu = ctypes.CDLL('libcuda.so.1')
def ok(r, what):
    if r != 0: sys.exit(f'{what} failed: {r}')
ok(cu.cuInit(0), 'cuInit')
v = ctypes.c_int(); ok(cu.cuDriverGetVersion(ctypes.byref(v)), 'version'); print('driver API version', v.value)
n = ctypes.c_int(); ok(cu.cuDeviceGetCount(ctypes.byref(n)), 'count'); print('devices', n.value)
dev = ctypes.c_int(); ok(cu.cuDeviceGet(ctypes.byref(dev), 0), 'get')
name = ctypes.create_string_buffer(128); ok(cu.cuDeviceGetName(name, 128, dev), 'name'); print('name', name.value.decode())
tot = ctypes.c_size_t(); ok(cu.cuDeviceTotalMem_v2(ctypes.byref(tot), dev), 'mem'); print('total memory bytes', tot.value)
for a, num, doc in attrs:
    out = ctypes.c_int()
    r = cu.cuDeviceGetAttribute(ctypes.byref(out), int(num), dev)
    doc = ' '.join((doc or '').split())[:90]
    print(f'{int(num):4d} {a[20:]:<52} {out.value if r == 0 else "ERR "+str(r):>12}  {doc}')
