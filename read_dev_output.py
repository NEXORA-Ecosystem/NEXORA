import os
output_path = r'C:\Users\mirro\.local\share\opencode\shell\20fb41131fcc69d7559d9fa5c7f03f144da74322\sh_2b6be5041001v8xRxF3Ij5EuoF.out'
if os.path.exists(output_path):
    with open(output_path, 'r') as f:
        content = f.read()
        print(content[-2000:] if len(content) > 2000 else content)
else:
    print("Output file not found yet")