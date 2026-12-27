import os

path = r'C:\xampp\htdocs\nxl\templates\web'
for root, dirs, files in os.walk(path):
    depth = root.replace(path, '').count(os.sep)
    indent = '  ' * depth
    for f in files:
        fp = os.path.join(root, f)
        rel = os.path.relpath(fp, path)
        print(f'{indent}{rel}')
    for d in dirs:
        dp = os.path.join(root, d)
        rel = os.path.relpath(dp, path)
        print(f'{indent}{rel}/')