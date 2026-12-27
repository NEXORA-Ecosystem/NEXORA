import subprocess, os

# Kill any process on port 3000
result = subprocess.run(['netstat', '-ano'], capture_output=True, text=True)
for line in result.stdout.split('\n'):
    if ':3000' in line and 'LISTENING' in line:
        parts = line.split()
        pid = parts[-1]
        print(f"Found process on port 3000: PID {pid}")
        try:
            os.system(f"taskkill /F /PID {pid}")
            print(f"Killed PID {pid}")
        except:
            print(f"Could not kill PID {pid}")
        break
else:
    print("No process found on port 3000")