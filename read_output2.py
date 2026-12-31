import os
output_path = r'C:\Users\mirro\.local\share\opencode\shell\20fb706ff36001bgqaxnpcMU3yd1.out'
if os.path.exists(output_path):
    with open(output_path, 'r') as f:
        content = f.read()
        print(content[-300:] if len(content) > 300 else content)
else:
    print("Output file not found yet")