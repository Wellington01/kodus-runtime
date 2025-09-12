import { useQuery } from '@tanstack/react-query'

interface Stats {
    totalEvents: number
    treeStats: string
}

export default function Dashboard() {
    const { data: stats, isLoading, error } = useQuery<Stats>({
        queryKey: ['stats'],
        queryFn: async () => {
            const response = await fetch('/api/events/stats')
            if (!response.ok) {
                throw new Error('Failed to fetch stats')
            }
            return response.json().then(data => data.stats)
        },
        refetchInterval: 5000, // Refetch every 5 seconds
    })

    if (isLoading) {
        return <div className="text-center py-12">Loading...</div>
    }

    if (error) {
        return <div className="text-center py-12 text-red-600">Error loading stats</div>
    }

    return (
        <div className="space-y-6">
            <div>
                <h1 className="text-2xl font-bold text-gray-900">Dashboard</h1>
                <p className="mt-2 text-sm text-gray-700">
                    Monitor your Kodus Runtime events and workflows
                </p>
            </div>

            <div className="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3">
                <div className="bg-white overflow-hidden shadow rounded-lg">
                    <div className="p-5">
                        <div className="flex items-center">
                            <div className="flex-shrink-0">
                                <div className="w-8 h-8 bg-blue-500 rounded-md flex items-center justify-center">
                                    <span className="text-white text-sm font-semibold">E</span>
                                </div>
                            </div>
                            <div className="ml-5 w-0 flex-1">
                                <dl>
                                    <dt className="text-sm font-medium text-gray-500 truncate">
                                        Total Events
                                    </dt>
                                    <dd className="text-lg font-medium text-gray-900">
                                        {stats?.totalEvents || 0}
                                    </dd>
                                </dl>
                            </div>
                        </div>
                    </div>
                </div>

                <div className="bg-white overflow-hidden shadow rounded-lg">
                    <div className="p-5">
                        <div className="flex items-center">
                            <div className="flex-shrink-0">
                                <div className="w-8 h-8 bg-green-500 rounded-md flex items-center justify-center">
                                    <span className="text-white text-sm font-semibold">W</span>
                                </div>
                            </div>
                            <div className="ml-5 w-0 flex-1">
                                <dl>
                                    <dt className="text-sm font-medium text-gray-500 truncate">
                                        Active Workflows
                                    </dt>
                                    <dd className="text-lg font-medium text-gray-900">
                                        0
                                    </dd>
                                </dl>
                            </div>
                        </div>
                    </div>
                </div>

                <div className="bg-white overflow-hidden shadow rounded-lg">
                    <div className="p-5">
                        <div className="flex items-center">
                            <div className="flex-shrink-0">
                                <div className="w-8 h-8 bg-yellow-500 rounded-md flex items-center justify-center">
                                    <span className="text-white text-sm font-semibold">Q</span>
                                </div>
                            </div>
                            <div className="ml-5 w-0 flex-1">
                                <dl>
                                    <dt className="text-sm font-medium text-gray-500 truncate">
                                        Queue Size
                                    </dt>
                                    <dd className="text-lg font-medium text-gray-900">
                                        0
                                    </dd>
                                </dl>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    )
}
